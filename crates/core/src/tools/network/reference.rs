// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

//! Cheat sheet: searchable HTTP status codes, well-known ports, POSIX signals and exit codes.

use crate::i18n::tr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Entry {
    pub code: &'static str,
    pub name: &'static str,
    pub detail: &'static str,
}

const fn e(code: &'static str, name: &'static str, detail: &'static str) -> Entry {
    Entry { code, name, detail }
}

pub const HTTP: &[Entry] = &[
    e("100", "Continue", "Send the rest of the request body"),
    e("101", "Switching Protocols", "Upgrade accepted, for example to WebSocket"),
    e("103", "Early Hints", "Preload headers before the final response"),
    e("200", "OK", "Request succeeded"),
    e("201", "Created", "A new resource exists, see Location"),
    e("202", "Accepted", "Queued for processing, not finished yet"),
    e("204", "No Content", "Succeeded with an empty body"),
    e("206", "Partial Content", "Answer to a Range request"),
    e("301", "Moved Permanently", "Update links; the method may change to GET"),
    e("302", "Found", "Temporary redirect; the method may change to GET"),
    e("303", "See Other", "Fetch the result with GET at Location"),
    e("304", "Not Modified", "The cached copy is still valid"),
    e("307", "Temporary Redirect", "Temporary, method and body preserved"),
    e("308", "Permanent Redirect", "Permanent, method and body preserved"),
    e("400", "Bad Request", "Malformed syntax or invalid parameters"),
    e("401", "Unauthorized", "Missing or invalid credentials"),
    e("403", "Forbidden", "Authenticated but not allowed"),
    e("404", "Not Found", "No resource at this URL"),
    e("405", "Method Not Allowed", "See the Allow header for valid methods"),
    e("406", "Not Acceptable", "Cannot satisfy the Accept headers"),
    e("408", "Request Timeout", "The client took too long to send"),
    e("409", "Conflict", "Clashes with the current state, for example an edit conflict"),
    e("410", "Gone", "Permanently removed"),
    e("412", "Precondition Failed", "If-Match or similar did not hold"),
    e("413", "Content Too Large", "Body exceeds the server limit"),
    e("415", "Unsupported Media Type", "Check the Content-Type header"),
    e("418", "I'm a teapot", "RFC 2324 joke, sometimes used to block bots"),
    e("422", "Unprocessable Content", "Well-formed but semantically invalid"),
    e("425", "Too Early", "Refused to risk a replayed request"),
    e("426", "Upgrade Required", "Switch to the protocol in Upgrade"),
    e("428", "Precondition Required", "Send a conditional request"),
    e("429", "Too Many Requests", "Rate limited, see Retry-After"),
    e("431", "Header Fields Too Large", "Shrink headers or cookies"),
    e("451", "Unavailable For Legal Reasons", "Blocked by legal demand"),
    e("500", "Internal Server Error", "Unhandled failure in the application"),
    e("501", "Not Implemented", "Method not supported by the server"),
    e("502", "Bad Gateway", "The upstream sent an invalid response"),
    e("503", "Service Unavailable", "Overloaded or in maintenance"),
    e("504", "Gateway Timeout", "The upstream did not answer in time"),
    e("507", "Insufficient Storage", "WebDAV: out of space"),
    e("511", "Network Authentication Required", "Captive portal sign-in needed"),
];

pub const PORTS: &[Entry] = &[
    e("20-21", "FTP", "File transfer, data and control"),
    e("22", "SSH", "Secure shell, SFTP and SCP"),
    e("23", "Telnet", "Unencrypted remote shell"),
    e("25", "SMTP", "Mail relay between servers"),
    e("53", "DNS", "Name resolution, UDP and TCP"),
    e("67-68", "DHCP", "Address assignment, UDP"),
    e("80", "HTTP", "Web, unencrypted"),
    e("88", "Kerberos", "Network authentication"),
    e("110", "POP3", "Mail retrieval"),
    e("123", "NTP", "Time synchronisation, UDP"),
    e("143", "IMAP", "Mail access"),
    e("161-162", "SNMP", "Device monitoring and traps, UDP"),
    e("179", "BGP", "Routing between autonomous systems"),
    e("389", "LDAP", "Directory access"),
    e("443", "HTTPS", "Web over TLS, HTTP/3 over UDP"),
    e("445", "SMB", "Windows file sharing"),
    e("465", "SMTPS", "Mail submission over implicit TLS"),
    e("514", "Syslog", "Log forwarding, UDP"),
    e("587", "Submission", "Mail submission with STARTTLS"),
    e("631", "IPP", "Printing, CUPS"),
    e("636", "LDAPS", "LDAP over TLS"),
    e("853", "DNS over TLS", "Encrypted name resolution"),
    e("993", "IMAPS", "IMAP over TLS"),
    e("995", "POP3S", "POP3 over TLS"),
    e("1433", "SQL Server", "Microsoft SQL Server"),
    e("1521", "Oracle", "Oracle database listener"),
    e("1883", "MQTT", "IoT messaging, 8883 over TLS"),
    e("2049", "NFS", "Network file system"),
    e("2375-2376", "Docker", "Engine API, 2376 over TLS"),
    e("2379-2380", "etcd", "Client and peer traffic"),
    e("3000", "Dev server", "Node, Rails, Grafana default"),
    e("3306", "MySQL", "MySQL and MariaDB"),
    e("3389", "RDP", "Windows remote desktop"),
    e("5000", "Dev server", "Flask default, Docker registry"),
    e("5173", "Vite", "Vite dev server"),
    e("5432", "PostgreSQL", "PostgreSQL database"),
    e("5672", "AMQP", "RabbitMQ, console on 15672"),
    e("5900", "VNC", "Remote framebuffer"),
    e("6379", "Redis", "Redis and Valkey"),
    e("6443", "Kubernetes", "API server"),
    e("8080", "HTTP alternate", "Proxies, Tomcat, Jenkins"),
    e("8443", "HTTPS alternate", "Admin consoles"),
    e("9090", "Prometheus", "Metrics server"),
    e("9092", "Kafka", "Broker"),
    e("9200", "Elasticsearch", "REST API, also OpenSearch"),
    e("10250", "Kubelet", "Kubernetes node agent"),
    e("11211", "Memcached", "In-memory cache"),
    e("27017", "MongoDB", "MongoDB database"),
    e("51820", "WireGuard", "VPN, UDP"),
];

/// Signal numbers are those of Linux on x86 and ARM.
pub const SIGNALS: &[Entry] = &[
    e("1", "SIGHUP", "Terminal closed; daemons usually reload"),
    e("2", "SIGINT", "Ctrl+C"),
    e("3", "SIGQUIT", "Ctrl+\\, quits with a core dump"),
    e("4", "SIGILL", "Illegal instruction"),
    e("6", "SIGABRT", "abort() was called"),
    e("7", "SIGBUS", "Bad memory access, for example misaligned"),
    e("8", "SIGFPE", "Arithmetic error such as division by zero"),
    e("9", "SIGKILL", "Immediate kill, cannot be caught"),
    e("10", "SIGUSR1", "Application defined"),
    e("11", "SIGSEGV", "Invalid memory reference"),
    e("12", "SIGUSR2", "Application defined"),
    e("13", "SIGPIPE", "Write to a closed pipe"),
    e("14", "SIGALRM", "Timer from alarm()"),
    e("15", "SIGTERM", "Polite termination request, default of kill"),
    e("17", "SIGCHLD", "A child process stopped or exited"),
    e("18", "SIGCONT", "Resume if stopped"),
    e("19", "SIGSTOP", "Pause, cannot be caught"),
    e("20", "SIGTSTP", "Ctrl+Z"),
    e("28", "SIGWINCH", "Terminal window resized"),
];

pub const EXIT_CODES: &[Entry] = &[
    e("0", "Success", "The command completed"),
    e("1", "General error", "Catch-all failure"),
    e("2", "Usage error", "Misuse of a shell builtin or bad arguments"),
    e("124", "Timed out", "Reported by the timeout command"),
    e("126", "Not executable", "Found but permission denied"),
    e("127", "Command not found", "Check PATH and spelling"),
    e("128+n", "Killed by signal n", "For example 128 + 15 = 143"),
    e("130", "Interrupted", "SIGINT, Ctrl+C"),
    e("134", "Aborted", "SIGABRT"),
    e("137", "Killed", "SIGKILL, often the out-of-memory killer"),
    e("139", "Segmentation fault", "SIGSEGV"),
    e("143", "Terminated", "SIGTERM"),
];

pub fn table(index: i32) -> &'static [Entry] {
    match index {
        1 => PORTS,
        2 => SIGNALS,
        3 => EXIT_CODES,
        _ => HTTP,
    }
}

pub fn search(index: i32, query: &str) -> Vec<&'static Entry> {
    let q = query.trim().to_lowercase();
    table(index)
        .iter()
        .filter(|e| {
            q.is_empty()
                || e.code.starts_with(&q)
                || in_range(e.code, &q)
                || e.name.to_lowercase().contains(&q)
                || e.detail.to_lowercase().contains(&q)
                || tr(e.name).to_lowercase().contains(&q)
                || tr(e.detail).to_lowercase().contains(&q)
        })
        .collect()
}

/// "162" matches the entry "161-162".
fn in_range(code: &str, q: &str) -> bool {
    match (code.split_once('-'), q.parse::<u32>()) {
        (Some((a, b)), Ok(n)) => a.parse().is_ok_and(|a: u32| a <= n) && b.parse().is_ok_and(|b: u32| n <= b),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_by_code_name_and_range() {
        assert_eq!(search(0, "429")[0].name, "Too Many Requests");
        assert_eq!(search(0, "teapot")[0].code, "418");
        assert_eq!(search(1, "162")[0].name, "SNMP");
        assert!(search(2, "sigterm").iter().any(|e| e.code == "15"));
        assert_eq!(search(3, "").len(), EXIT_CODES.len());
        assert!(search(0, "zzz").is_empty());
    }
}
