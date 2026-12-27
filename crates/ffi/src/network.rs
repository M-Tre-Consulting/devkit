// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

use devkit_core::tools::network::{dns, http_client, lan_scout, reference, subnet, tls_inspector};

use crate::{fail, filled, row, Result, Row};

#[uniffi::export]
pub fn calculate_subnet(address: String) -> Result<Vec<Row>> {
    let s = subnet::calculate(&subnet::SubnetInput { ip_or_cidr: address, prefix: None }).map_err(fail)?;
    Ok(filled(vec![
        row("Network", format!("{}{}", s.network_address, s.cidr_notation)),
        row("Usable hosts", s.host_count),
        row("First host", s.first_host),
        row("Last host", s.last_host),
        row("Broadcast", s.broadcast_address),
        row("Netmask", s.netmask),
        row("Wildcard mask", s.wildcard_mask),
    ]))
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ReferenceEntry {
    pub code: String,
    pub name: String,
    pub detail: String,
}

/// `table`: HTTP codes, ports, signals, exit codes.
#[uniffi::export]
pub fn search_reference(table: i32, query: String) -> Vec<ReferenceEntry> {
    reference::search(table, &query)
        .into_iter()
        .map(|e| ReferenceEntry { code: e.code.into(), name: e.name.into(), detail: e.detail.into() })
        .collect()
}

// HTTP Client

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct HttpRequest {
    /// GET, POST, PUT, DELETE, PATCH, HEAD.
    pub method: i32,
    pub url: String,
    /// One `Name: value` per line.
    pub headers: String,
    pub body: String,
}

impl From<HttpRequest> for http_client::HttpRequest {
    fn from(r: HttpRequest) -> Self {
        http_client::HttpRequest {
            method: http_client::HttpMethod::from_index(r.method),
            url: r.url.trim().into(),
            headers: http_client::parse_headers_str(&r.headers),
            body: r.body,
        }
    }
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct HttpResponse {
    pub status: u16,
    pub status_text: String,
    pub total_ms: u64,
    pub first_byte_ms: u64,
    pub size: u64,
    pub headers: Vec<Row>,
    /// Indented when it is JSON.
    pub body: String,
    pub content_type: String,
    /// Where redirects led, if anywhere.
    pub redirected_to: Option<String>,
    pub truncated: bool,
}

#[uniffi::export]
pub fn import_curl(command: String) -> Result<HttpRequest> {
    let r = http_client::parse_curl(&command).map_err(fail)?;
    Ok(HttpRequest {
        method: r.method as i32,
        headers: http_client::format_headers_str(&r.headers),
        url: r.url,
        body: r.body,
    })
}

#[uniffi::export]
pub fn export_curl(request: HttpRequest) -> String {
    http_client::export_to_curl(&request.into())
}

/// Blocking.
#[uniffi::export]
pub fn send_request(request: HttpRequest) -> Result<HttpResponse> {
    let request = http_client::HttpRequest::from(request);
    let r = http_client::execute_request(&request).map_err(fail)?;
    let moved = r.final_url.trim_end_matches('/') != request.url.trim_end_matches('/');
    Ok(HttpResponse {
        status: r.status_code,
        status_text: r.status_text,
        total_ms: r.latency_ms,
        first_byte_ms: r.ttfb_ms,
        size: r.content_length as u64,
        headers: r.headers.iter().map(|(k, v)| row(k, v.as_str())).collect(),
        body: if r.pretty_body.is_empty() { r.body } else { r.pretty_body },
        content_type: r.content_type,
        redirected_to: moved.then_some(r.final_url),
        truncated: r.truncated,
    })
}

// LAN Scout. The app finds its own address and gateway: iOS only tells them to Apple's frameworks.

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct LanHost {
    pub ip: String,
    pub latency_ms: u64,
    pub open_ports: String,
    pub is_self: bool,
    pub is_gateway: bool,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct LanPort {
    pub port: u16,
    pub is_open: bool,
    pub service: String,
    pub detail: String,
    pub latency_ms: u64,
    pub speaks_tls: bool,
    pub speaks_http: bool,
}

/// How many addresses [`discover_hosts`] would try.
#[uniffi::export]
pub fn sweep_size(device_ip: String, prefix: u8) -> u32 {
    lan_scout::sweep_targets(&device_ip, prefix).map_or(0, |t| t.len() as u32)
}

/// Blocking.
#[uniffi::export]
pub fn discover_hosts(device_ip: String, prefix: u8, gateway: String, timeout_ms: u64) -> Result<Vec<LanHost>> {
    let hosts = lan_scout::discover_hosts(&device_ip, prefix, &gateway, timeout_ms.max(100)).map_err(fail)?;
    Ok(hosts
        .into_iter()
        .map(|h| LanHost {
            ip: h.ip,
            latency_ms: h.latency_ms,
            open_ports: h.open_ports,
            is_self: h.is_self,
            is_gateway: h.is_gateway,
        })
        .collect())
}

/// Blocking. Without `ports`, tries the services DevKit knows.
#[uniffi::export]
pub fn scan_ports(host: String, ports: Option<String>, timeout_ms: u64) -> Result<Vec<LanPort>> {
    let ports = match ports {
        Some(spec) => lan_scout::parse_port_spec(&spec).map_err(fail)?,
        None => lan_scout::KNOWN_SERVICES.iter().map(|s| s.port).collect(),
    };
    let found = lan_scout::scan_ports(host.trim(), &ports, timeout_ms.max(100)).map_err(fail)?;
    Ok(found
        .into_iter()
        .map(|p| LanPort {
            port: p.port,
            is_open: p.is_open,
            speaks_tls: matches!(p.port, 443 | 465 | 636 | 853 | 990 | 993 | 995 | 6443 | 8443),
            speaks_http: matches!(p.port, 80 | 3000..=3010 | 5000 | 8000..=8100 | 8888 | 9000 | 9090),
            service: p.service_name,
            detail: p.description,
            latency_ms: p.latency_ms,
        })
        .collect())
}

// TLS Inspector

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TlsCertificate {
    pub name: String,
    pub is_ca: bool,
    pub days_left: i64,
    pub rows: Vec<Row>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TlsReport {
    pub host: String,
    pub trusted: bool,
    pub hostname_matches: bool,
    pub verify_error: String,
    pub rows: Vec<Row>,
    pub chain: Vec<TlsCertificate>,
}

/// Blocking.
#[uniffi::export]
pub fn inspect_tls(target: String) -> Result<TlsReport> {
    let r = tls_inspector::inspect(&target, 8000).map_err(fail)?;
    Ok(TlsReport {
        rows: filled(vec![
            row("Protocol", r.protocol),
            row("Cipher suite", r.cipher_suite),
            row("Address", format!("{}:{}", r.ip, r.port)),
            row("ALPN", r.alpn),
            row("Timing", format!("{} ms connect, {} ms handshake", r.connect_ms, r.handshake_ms)),
        ]),
        host: r.host,
        trusted: r.trusted,
        hostname_matches: r.hostname_matches,
        verify_error: r.verify_error,
        chain: r
            .chain
            .into_iter()
            .map(|c| TlsCertificate {
                name: if c.common_name.is_empty() { c.subject.clone() } else { c.common_name },
                is_ca: c.is_ca,
                days_left: c.days_left,
                rows: filled(vec![
                    row("Valid from", c.not_before),
                    row("Valid until", c.not_after),
                    row("Subject", c.subject),
                    row("Issuer", c.issuer),
                    row("Alternative names", c.sans.join(", ")),
                    row("Public key", c.public_key),
                    row("Signature", c.signature_algorithm),
                    row("SHA-256 fingerprint", c.sha256),
                    row("Serial number", c.serial),
                ]),
            })
            .collect(),
    })
}

// DNS Lookup

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct DnsRecord {
    pub kind: String,
    pub name: String,
    pub value: String,
    pub ttl_seconds: u32,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct DnsReport {
    pub records: Vec<DnsRecord>,
    pub server: String,
    pub elapsed_ms: u64,
}

/// Blocking. `kind`: common types together, A, AAAA, CNAME, MX, NS, TXT, SOA, CAA.
#[uniffi::export]
pub fn lookup_dns(target: String, kind: i32, server: String) -> Result<DnsReport> {
    let r = dns::lookup(&target, kind, &server).map_err(fail)?;
    Ok(DnsReport {
        server: r.server,
        elapsed_ms: r.elapsed_ms,
        records: r
            .records
            .into_iter()
            .map(|r| DnsRecord { kind: r.kind, name: r.name, value: r.value, ttl_seconds: r.ttl })
            .collect(),
    })
}
