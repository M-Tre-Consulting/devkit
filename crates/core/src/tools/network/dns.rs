// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! DNS lookup: a small resolver client speaking the wire protocol directly, so queries go to
//! the server the user picked and nowhere else.

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpStream, UdpSocket};
use std::time::{Duration, Instant};

pub const DEFAULT_SERVER: &str = "1.1.1.1";

/// Record types offered by the UI (index 0 = the common set below).
const TYPES: &[(&str, u16)] =
    &[("A", 1), ("AAAA", 28), ("CNAME", 5), ("MX", 15), ("NS", 2), ("TXT", 16), ("SOA", 6), ("CAA", 257), ("PTR", 12)];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsRecord {
    pub kind: String,
    pub name: String,
    pub value: String,
    pub ttl: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DnsReport {
    pub records: Vec<DnsRecord>,
    pub server: String,
    pub elapsed_ms: u64,
}

fn type_name(code: u16) -> String {
    TYPES.iter().find(|(_, c)| *c == code).map(|(n, _)| n.to_string()).unwrap_or_else(|| format!("TYPE{code}"))
}

/// in-addr.arpa / ip6.arpa name used for reverse lookups.
pub fn reverse_name(ip: IpAddr) -> String {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            format!("{}.{}.{}.{}.in-addr.arpa", o[3], o[2], o[1], o[0])
        }
        IpAddr::V6(v6) => {
            let nibbles: Vec<String> =
                v6.octets().iter().rev().flat_map(|b| [b & 15, b >> 4]).map(|n| format!("{n:x}")).collect();
            format!("{}.ip6.arpa", nibbles.join("."))
        }
    }
}

/// Look `target` up. `type_index` 0 queries A, AAAA, CNAME, MX, NS and TXT in parallel; other
/// values pick one type. IP addresses are always resolved in reverse.
pub fn lookup(target: &str, type_index: i32, server: &str) -> Result<DnsReport, String> {
    let host = target.trim().trim_end_matches('.');
    // Accept a pasted URL as well as a bare name.
    let host = host.split_once("://").map(|(_, r)| r).unwrap_or(host);
    let host = host.split(['/', '?', '#']).next().unwrap_or(host);
    if host.is_empty() {
        return Err("Enter a domain name or IP address".into());
    }
    let server = if server.trim().is_empty() { DEFAULT_SERVER } else { server.trim() };
    let server_ip: IpAddr = server.parse().map_err(|_| format!("'{server}' is not a DNS server IP address"))?;
    let addr = SocketAddr::new(server_ip, 53);

    let (name, types): (String, Vec<u16>) = match host.parse::<IpAddr>() {
        Ok(ip) => (reverse_name(ip), vec![12]),
        Err(_) => (
            url::Host::parse(host).map(|h| h.to_string()).unwrap_or_else(|_| host.to_string()),
            match type_index {
                i if i >= 1 && (i as usize) <= TYPES.len() => vec![TYPES[i as usize - 1].1],
                _ => TYPES[..6].iter().map(|(_, c)| *c).collect(),
            },
        ),
    };

    let start = Instant::now();
    let results: Vec<Result<Vec<DnsRecord>, String>> = std::thread::scope(|scope| {
        let handles: Vec<_> = types.iter().map(|&t| (t, scope.spawn({ let n = &name; move || query(n, t, addr) }))).collect();
        handles.into_iter().map(|(_, h)| h.join().unwrap_or_else(|_| Err("DNS query failed".into()))).collect()
    });
    let elapsed_ms = start.elapsed().as_millis() as u64;

    let mut records: Vec<DnsRecord> = Vec::new();
    let mut first_error = None;
    for r in results {
        match r {
            // A and AAAA answers both repeat the CNAME chain.
            Ok(list) => list.into_iter().for_each(|rec| {
                if !records.contains(&rec) {
                    records.push(rec);
                }
            }),
            Err(e) => {
                first_error.get_or_insert(e);
            }
        }
    }
    match (records.is_empty(), first_error) {
        (true, Some(e)) => Err(e),
        (true, None) => Err(format!("No matching records for {name}")),
        _ => Ok(DnsReport { records, server: server.to_string(), elapsed_ms }),
    }
}

fn build_query(id: u16, name: &str, qtype: u16) -> Result<Vec<u8>, String> {
    let mut q = Vec::with_capacity(name.len() + 18);
    q.extend_from_slice(&id.to_be_bytes());
    q.extend_from_slice(&[0x01, 0x00, 0, 1, 0, 0, 0, 0, 0, 0]); // recursion desired, one question
    for label in name.split('.') {
        if label.is_empty() || label.len() > 63 {
            return Err(format!("'{name}' is not a valid domain name"));
        }
        q.push(label.len() as u8);
        q.extend_from_slice(label.as_bytes());
    }
    if q.len() > 12 + 254 {
        return Err("Domain name is too long".into());
    }
    q.push(0);
    q.extend_from_slice(&qtype.to_be_bytes());
    q.extend_from_slice(&1u16.to_be_bytes());
    Ok(q)
}

fn query(name: &str, qtype: u16, server: SocketAddr) -> Result<Vec<DnsRecord>, String> {
    let mut id = [0u8; 2];
    getrandom::fill(&mut id).map_err(|e| e.to_string())?;
    let id = u16::from_be_bytes(id);
    let q = build_query(id, name, qtype)?;

    let bind = if server.is_ipv4() { SocketAddr::from((Ipv4Addr::UNSPECIFIED, 0)) } else { SocketAddr::from((Ipv6Addr::UNSPECIFIED, 0)) };
    let socket = UdpSocket::bind(bind).map_err(|e| format!("Network unavailable: {e}"))?;
    socket.connect(server).map_err(|e| format!("Network unavailable: {e}"))?;
    socket.set_read_timeout(Some(Duration::from_millis(1500))).map_err(|e| e.to_string())?;

    let mut buf = [0u8; 4096];
    for _attempt in 0..2 {
        socket.send(&q).map_err(|e| format!("Could not reach {}: {e}", server.ip()))?;
        while let Ok(n) = socket.recv(&mut buf) {
            let msg = &buf[..n];
            if n < 12 || msg[..2] != id.to_be_bytes() {
                continue; // stray datagram
            }
            if msg[2] & 0x02 != 0 {
                return parse_response(&query_tcp(&q, server)?, qtype);
            }
            return parse_response(msg, qtype);
        }
    }
    Err(format!("{} did not answer in time", server.ip()))
}

/// Answers that do not fit a datagram are fetched again over TCP.
fn query_tcp(q: &[u8], server: SocketAddr) -> Result<Vec<u8>, String> {
    let run = || -> std::io::Result<Vec<u8>> {
        let mut s = TcpStream::connect_timeout(&server, Duration::from_secs(3))?;
        s.set_read_timeout(Some(Duration::from_secs(3)))?;
        s.write_all(&(q.len() as u16).to_be_bytes())?;
        s.write_all(q)?;
        let mut len = [0u8; 2];
        s.read_exact(&mut len)?;
        let mut msg = vec![0u8; u16::from_be_bytes(len) as usize];
        s.read_exact(&mut msg)?;
        Ok(msg)
    };
    run().map_err(|e| format!("DNS over TCP failed: {e}"))
}

fn be16(msg: &[u8], pos: usize) -> Option<u16> {
    Some(u16::from_be_bytes(msg.get(pos..pos + 2)?.try_into().ok()?))
}

fn be32(msg: &[u8], pos: usize) -> Option<u32> {
    Some(u32::from_be_bytes(msg.get(pos..pos + 4)?.try_into().ok()?))
}

/// Read a possibly compressed name; returns it with the position after it.
fn read_name(msg: &[u8], mut pos: usize) -> Option<(String, usize)> {
    let mut labels: Vec<String> = Vec::new();
    let mut end = None;
    for _ in 0..128 {
        let len = *msg.get(pos)? as usize;
        if len == 0 {
            return Some((labels.join("."), end.unwrap_or(pos + 1)));
        }
        if len & 0xC0 == 0xC0 {
            end.get_or_insert(pos + 2);
            pos = (be16(msg, pos)? & 0x3FFF) as usize;
            continue;
        }
        labels.push(String::from_utf8_lossy(msg.get(pos + 1..pos + 1 + len)?).into_owned());
        pos += 1 + len;
    }
    None // pointer loop
}

pub fn parse_response(msg: &[u8], qtype: u16) -> Result<Vec<DnsRecord>, String> {
    let malformed = || "The server sent a malformed answer".to_string();
    let rcode = msg.get(3).ok_or_else(malformed)? & 0x0F;
    match rcode {
        0 => {}
        2 => return Err("The server failed to resolve this name (SERVFAIL)".into()),
        3 => return Err("This domain does not exist (NXDOMAIN)".into()),
        5 => return Err("The server refused the query".into()),
        c => return Err(format!("DNS error code {c}")),
    }
    let questions = be16(msg, 4).ok_or_else(malformed)?;
    let answers = be16(msg, 6).ok_or_else(malformed)?;
    let mut pos = 12;
    for _ in 0..questions {
        pos = read_name(msg, pos).ok_or_else(malformed)?.1 + 4;
    }
    let mut out = Vec::new();
    for _ in 0..answers {
        let (name, p) = read_name(msg, pos).ok_or_else(malformed)?;
        let kind = be16(msg, p).ok_or_else(malformed)?;
        let ttl = be32(msg, p + 4).ok_or_else(malformed)?;
        let len = be16(msg, p + 8).ok_or_else(malformed)? as usize;
        let start = p + 10;
        let value = msg.get(start..start + len).and_then(|_| rdata(msg, kind, start, len)).ok_or_else(malformed)?;
        if kind == qtype || kind == 5 {
            out.push(DnsRecord { kind: type_name(kind), name, value, ttl });
        }
        pos = start + len;
    }
    Ok(out)
}

fn rdata(msg: &[u8], kind: u16, start: usize, len: usize) -> Option<String> {
    let data = msg.get(start..start + len)?;
    Some(match kind {
        1 => Ipv4Addr::from(<[u8; 4]>::try_from(data).ok()?).to_string(),
        28 => Ipv6Addr::from(<[u8; 16]>::try_from(data).ok()?).to_string(),
        2 | 5 | 12 => read_name(msg, start)?.0,
        15 => {
            let host = read_name(msg, start + 2)?.0;
            if host.is_empty() {
                // RFC 7505: a lone root name
                "accepts no mail (null MX)".into()
            } else {
                format!("{} {host}", be16(msg, start)?)
            }
        }
        16 => {
            let (mut s, mut i) = (Vec::new(), 0);
            while i < data.len() {
                let n = data[i] as usize;
                s.extend_from_slice(data.get(i + 1..i + 1 + n)?);
                i += 1 + n;
            }
            String::from_utf8_lossy(&s).into_owned()
        }
        6 => {
            let (primary, p) = read_name(msg, start)?;
            let (mailbox, p) = read_name(msg, p)?;
            format!("{primary} {mailbox} serial {}", be32(msg, p)?)
        }
        257 => {
            let tag_len = *data.get(1)? as usize;
            let tag = String::from_utf8_lossy(data.get(2..2 + tag_len)?).into_owned();
            format!("{} {tag} \"{}\"", data[0], String::from_utf8_lossy(data.get(2 + tag_len..)?))
        }
        _ => hex::encode(data),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn answer(kind: u16, rdata: &[u8]) -> Vec<u8> {
        let mut m = build_query(7, "example.com", kind).unwrap();
        m[2] = 0x81;
        m[3] = 0x80;
        m[7] = 1;
        m.extend_from_slice(&[0xC0, 12]); // name: pointer to the question
        m.extend_from_slice(&kind.to_be_bytes());
        m.extend_from_slice(&[0, 1, 0, 0, 1, 44]);
        m.extend_from_slice(&(rdata.len() as u16).to_be_bytes());
        m.extend_from_slice(rdata);
        m
    }

    #[test]
    fn parses_records_with_compression() {
        let r = parse_response(&answer(1, &[93, 184, 216, 34]), 1).unwrap();
        assert_eq!(r, vec![DnsRecord { kind: "A".into(), name: "example.com".into(), value: "93.184.216.34".into(), ttl: 300 }]);
        let r = parse_response(&answer(15, &[0, 10, 4, b'm', b'a', b'i', b'l', 0xC0, 12]), 15).unwrap();
        assert_eq!(r[0].value, "10 mail.example.com");
        let r = parse_response(&answer(15, &[0, 0, 0]), 15).unwrap();
        assert_eq!(r[0].value, "accepts no mail (null MX)");
        let r = parse_response(&answer(16, b"\x02hi\x03 yo"), 16).unwrap();
        assert_eq!(r[0].value, "hi yo");
        let r = parse_response(&answer(257, b"\x00\x05issueletsencrypt.org"), 257).unwrap();
        assert_eq!(r[0].value, "0 issue \"letsencrypt.org\"");
    }

    #[test]
    fn hostile_answers_never_panic() {
        let good = answer(15, &[0, 10, 4, b'm', b'a', b'i', b'l', 0xC0, 12]);
        for cut in 0..good.len() {
            let _ = parse_response(&good[..cut], 15);
        }
        for i in 0..good.len() {
            let mut bad = good.clone();
            bad[i] = 0xFF;
            let _ = parse_response(&bad, 15);
        }
        // A name that points to itself.
        assert!(read_name(&[0xC0, 0], 0).is_none());
        let mut nx = good;
        nx[3] = 0x83;
        assert!(parse_response(&nx, 15).unwrap_err().contains("NXDOMAIN"));
    }

    #[test]
    fn names() {
        assert_eq!(reverse_name("8.8.4.4".parse().unwrap()), "4.4.8.8.in-addr.arpa");
        assert!(reverse_name("::1".parse().unwrap()).starts_with("1.0.0.0"));
        assert!(build_query(1, "a..b", 1).is_err());
        assert!(build_query(1, &"a".repeat(64), 1).is_err());
        assert!(lookup("", 0, "").is_err());
        assert!(lookup("example.com", 0, "nope").is_err());
    }
}
