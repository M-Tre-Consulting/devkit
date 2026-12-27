// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

use devkit_core::i18n::{tr, tr_message, trf};
use devkit_core::tools::network::{dns, http_client, lan_scout, reference, subnet, tls_inspector};
use devkit_platform as platform;
use devkit_ui::{
    AppWindow, DnsRecord, DnsResult, HostItem, HttpRequest, HttpResult, LanResult, NetworkApi, PortItem,
    ReferenceItem, TlsCert, TlsResult,
};
use slint::ComponentHandle;

use super::{error, in_background, model, row, rows, rows_result, weak};

pub fn bind(ui: &AppWindow) {
    let api = ui.global::<NetworkApi>();

    api.on_subnet(|address| {
        let input = subnet::SubnetInput { ip_or_cidr: address.into(), prefix: None };
        rows_result(subnet::calculate(&input).map_err(|e| e.to_string()).map(|s| {
            vec![
                row("Network", format!("{}{}", s.network_address, s.cidr_notation)),
                row("Usable hosts", s.host_count),
                row("First host", s.first_host),
                row("Last host", s.last_host),
                row("Broadcast", s.broadcast_address),
                row("Netmask", s.netmask),
                row("Wildcard mask", s.wildcard_mask),
            ]
        }))
    });

    api.on_reference(|table, query| {
        let found = reference::search(table, &query);
        model(
            found
                .into_iter()
                .map(|e| ReferenceItem { code: e.code.into(), name: tr(e.name).into(), detail: tr(e.detail).into() })
                .collect(),
        )
    });

    bind_http(&api, weak(ui));
    bind_lan(&api, weak(ui));

    let ui_weak = weak(ui);
    api.on_tls_inspect(move |target| {
        start(&ui_weak, |api| api.set_tls_busy(true));
        let target = target.to_string();
        in_background(
            &ui_weak,
            move || tls_inspector::inspect(&target, 8000),
            |ui, result| {
                let api = ui.global::<NetworkApi>();
                api.set_tls_busy(false);
                api.set_tls_result(match result {
                    Ok(report) => tls_result(report),
                    Err(e) => TlsResult { error: error(e), ..Default::default() },
                });
            },
        );
    });

    let ui_weak = weak(ui);
    api.on_dns_lookup(move |target, kind, server| {
        start(&ui_weak, |api| api.set_dns_busy(true));
        let target = target.to_string();
        let server = if server.is_empty() { dns::DEFAULT_SERVER.to_string() } else { server.to_string() };
        in_background(
            &ui_weak,
            move || dns::lookup(&target, kind, &server),
            |ui, result| {
                let api = ui.global::<NetworkApi>();
                api.set_dns_busy(false);
                api.set_dns_result(match result {
                    Ok(r) => DnsResult {
                        summary: trf("{} records from {} in {} ms", &[&r.records.len(), &r.server, &r.elapsed_ms]).into(),
                        records: model(
                            r.records
                                .into_iter()
                                .map(|r| DnsRecord {
                                    kind: r.kind.into(),
                                    name: r.name.into(),
                                    value: tr(&r.value).into(),
                                    ttl: ttl(r.ttl).into(),
                                })
                                .collect(),
                        ),
                        ..Default::default()
                    },
                    Err(e) => DnsResult { error: error(e), ..Default::default() },
                });
            },
        );
    });
}

fn start(ui: &slint::Weak<AppWindow>, mark: impl FnOnce(&NetworkApi<'_>)) {
    platform::haptic_tap();
    if let Some(ui) = ui.upgrade() {
        mark(&ui.global::<NetworkApi>());
    }
}

fn int(value: u64) -> i32 {
    value.min(i32::MAX as u64) as i32
}

fn ttl(seconds: u32) -> String {
    match seconds {
        0..=119 => format!("{seconds} s"),
        120..=7199 => format!("{} min", seconds / 60),
        7200..=172_799 => format!("{} h", seconds / 3600),
        _ => trf("{} days", &[&(seconds / 86400)]),
    }
}

fn size(bytes: usize) -> String {
    match bytes {
        0..=1023 => format!("{bytes} B"),
        1024..=1_048_575 => format!("{:.1} KB", bytes as f64 / 1024.0),
        _ => format!("{:.1} MB", bytes as f64 / 1_048_576.0),
    }
}

// HTTP Client

fn http_request(method: i32, url: &str, headers: &str, body: &str) -> http_client::HttpRequest {
    http_client::HttpRequest {
        method: http_client::HttpMethod::from_index(method),
        url: url.trim().into(),
        headers: http_client::parse_headers_str(headers),
        body: body.into(),
    }
}

fn bind_http(api: &NetworkApi<'_>, ui: slint::Weak<AppWindow>) {
    api.on_http_import_curl(|command| match http_client::parse_curl(&command) {
        Ok(r) => HttpRequest {
            method: r.method as i32,
            headers: http_client::format_headers_str(&r.headers).into(),
            url: r.url.into(),
            body: r.body.into(),
            error: "".into(),
        },
        Err(e) => HttpRequest { error: error(e), ..Default::default() },
    });
    api.on_http_export_curl(|method, url, headers, body| {
        http_client::export_to_curl(&http_request(method, &url, &headers, &body)).into()
    });
    api.on_http_send(move |method, url, headers, body| {
        start(&ui, |api| api.set_http_busy(true));
        let request = http_request(method, &url, &headers, &body);
        in_background(
            &ui,
            move || http_client::execute_request(&request).map(|r| (request.url, r)),
            |ui, result| {
                let api = ui.global::<NetworkApi>();
                api.set_http_busy(false);
                api.set_http_result(match result {
                    Ok((url, r)) => HttpResult {
                        status: r.status_code.into(),
                        status_text: r.status_text.into(),
                        latency_ms: int(r.latency_ms),
                        ttfb_ms: int(r.ttfb_ms),
                        size: size(r.content_length).into(),
                        headers: r.headers.iter().map(|(k, v)| format!("{k}: {v}")).collect::<Vec<_>>().join("\n").into(),
                        body: if r.pretty_body.is_empty() { r.body } else { r.pretty_body }.into(),
                        final_url: if r.final_url.trim_end_matches('/') == url.trim_end_matches('/') {
                            "".into()
                        } else {
                            r.final_url.into()
                        },
                        content_type: r.content_type.into(),
                        truncated: r.truncated,
                        error: "".into(),
                    },
                    Err(e) => HttpResult { error: error(e), ..Default::default() },
                });
            },
        );
    });
}

// LAN Scout

fn bind_lan(api: &NetworkApi<'_>, ui: slint::Weak<AppWindow>) {
    let ui_weak = ui.clone();
    api.on_refresh_network(move || refresh_network(&ui_weak));
    refresh_network(&ui);

    let ui_weak = ui.clone();
    api.on_lan_scan(move |host, timeout, custom, ports| {
        let host = host.trim().to_string();
        let ports = if custom {
            lan_scout::parse_port_spec(&ports)
        } else {
            Ok(lan_scout::KNOWN_SERVICES.iter().map(|s| s.port).collect())
        };
        let ports = match ports {
            Ok(ports) => ports,
            Err(e) => {
                start(&ui_weak, |api| api.set_lan_result(lan_error(e)));
                return;
            }
        };
        start(&ui_weak, |api| {
            api.set_lan_busy(true);
            api.set_lan_result(LanResult::default());
            api.set_lan_progress(trf("Checking {} ports on {}", &[&ports.len(), &host]).into());
        });
        in_background(
            &ui_weak,
            move || lan_scout::scan_ports(&host, &ports, timeout.max(100) as u64),
            |ui, result| finish_lan(&ui, result.map(ports_result)),
        );
    });

    api.on_lan_discover(move |timeout| {
        start(&ui, |api| {
            api.set_lan_busy(true);
            api.set_lan_result(LanResult::default());
            api.set_lan_progress(tr("Reading the network configuration").into());
        });
        let progress = ui.clone();
        in_background(
            &ui,
            move || {
                let net = lan_scout::detect_network_identity();
                publish_network(&progress, &net);
                let device = net.device_ip.unwrap_or_default();
                let prefix = net.prefix_len.unwrap_or(24);
                let probed = lan_scout::sweep_targets(&device, prefix).map(|t| t.len()).unwrap_or(0);
                if probed == 0 {
                    return Err("Not connected to a local network (Wi-Fi or Ethernet)".into());
                }
                let message = trf("Probing {} addresses around {}", &[&probed, &device]);
                let _ = progress
                    .upgrade_in_event_loop(move |ui| ui.global::<NetworkApi>().set_lan_progress(message.into()));
                let gateway = net.gateway_ip.unwrap_or_default();
                let hosts = lan_scout::discover_hosts(&device, prefix, &gateway, timeout.max(100) as u64)?;
                Ok((hosts, probed))
            },
            |ui, result| finish_lan(&ui, result.map(|(hosts, probed)| hosts_result(hosts, probed))),
        );
    });
}

fn finish_lan(ui: &AppWindow, result: Result<LanResult, String>) {
    let api = ui.global::<NetworkApi>();
    api.set_lan_busy(false);
    api.set_lan_progress("".into());
    api.set_lan_result(result.unwrap_or_else(lan_error));
}

fn lan_error(message: String) -> LanResult {
    LanResult { error: error(message), ..Default::default() }
}

fn ports_result(ports: Vec<lan_scout::PortScanResult>) -> LanResult {
    let all: Vec<PortItem> = ports
        .into_iter()
        .map(|p| PortItem {
            port: p.port.into(),
            is_open: p.is_open,
            speaks_tls: matches!(p.port, 443 | 465 | 636 | 853 | 990 | 993 | 995 | 6443 | 8443),
            speaks_http: matches!(p.port, 80 | 3000..=3010 | 5000 | 8000..=8100 | 8888 | 9000 | 9090),
            service: p.service_name.into(),
            detail: tr(&p.description).into(),
            latency_ms: int(p.latency_ms),
        })
        .collect();
    let open: Vec<PortItem> = all.iter().filter(|p| p.is_open).cloned().collect();
    LanResult {
        open_count: open.len() as i32,
        total_count: all.len() as i32,
        ports: model(all),
        open_ports: model(open),
        ..Default::default()
    }
}

fn hosts_result(hosts: Vec<lan_scout::HostResult>, probed: usize) -> LanResult {
    LanResult {
        hosts_probed: probed as i32,
        hosts: model(
            hosts
                .into_iter()
                .map(|h| HostItem {
                    ip: h.ip.into(),
                    latency_ms: int(h.latency_ms),
                    open_ports: h.open_ports.into(),
                    is_self: h.is_self,
                    is_gateway: h.is_gateway,
                })
                .collect(),
        ),
        ..Default::default()
    }
}

fn refresh_network(ui: &slint::Weak<AppWindow>) {
    let ui = ui.clone();
    // JNI and socket probes, kept away from startup.
    std::thread::spawn(move || publish_network(&ui, &lan_scout::detect_network_identity()));
}

fn publish_network(ui: &slint::Weak<AppWindow>, net: &lan_scout::NetworkIdentity) {
    let net = net.clone();
    let _ = ui.upgrade_in_event_loop(move |ui| {
        let api = ui.global::<NetworkApi>();
        let mut summary: Vec<String> = net.interface.into_iter().collect();
        summary.extend(net.prefix_len.map(|p| format!("/{p}")));
        if !net.dns_servers.is_empty() {
            summary.push(format!("DNS {}", net.dns_servers.join(", ")));
        }
        api.set_device_ip(net.device_ip.unwrap_or_else(|| tr("Not connected").into()).into());
        api.set_gateway(net.gateway_ip.unwrap_or_default().into());
        api.set_network_summary(summary.join("  ").into());
        // The lookup engine talks IPv4 or IPv6, but link-local servers need a zone it cannot name.
        let server = net.dns_servers.into_iter().find(|s| !s.to_lowercase().starts_with("fe80"));
        api.set_dns_server(server.unwrap_or_default().into());
    });
}

// TLS Inspector

fn tls_result(r: tls_inspector::TlsReport) -> TlsResult {
    TlsResult {
        rows: rows(vec![
            row("Protocol", r.protocol),
            row("Cipher suite", r.cipher_suite),
            row("Address", format!("{}:{}", r.ip, r.port)),
            row("ALPN", r.alpn),
            row("Timing", trf("{} ms connect, {} ms handshake", &[&r.connect_ms, &r.handshake_ms])),
        ]),
        host: r.host.into(),
        trusted: r.trusted,
        hostname_matches: r.hostname_matches,
        verify_error: tr_message(&r.verify_error).into(),
        chain: model(
            r.chain
                .into_iter()
                .map(|c| TlsCert {
                    name: if c.common_name.is_empty() { &c.subject } else { &c.common_name }.into(),
                    is_ca: c.is_ca,
                    days_left: c.days_left.clamp(-99_999, 99_999) as i32,
                    rows: rows(vec![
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
        ),
        error: "".into(),
    }
}
