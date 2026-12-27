// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

struct SubnetTool: View {
    @State private var address: String

    init(_ prefill: Prefill?) { _address = State(initialValue: prefill?.text ?? "192.168.1.0/24") }

    var body: some View {
        InputSection(title: "IPv4 address with prefix or mask", text: $address, prompt: "10.0.0.0/8", lines: 1...1, keyboard: .numbersAndPunctuation) {
            Presets(values: ["10.0.0.0/8", "172.16.0.0/12", "192.168.1.0/24", "192.168.1.64/28", "10.0.0.0/31"], selection: $address)
        }
        Outcome(result: address.isEmpty ? nil : Result { try calculateSubnet(address: address) }) { ValueRows(rows: $0) }
    }
}

struct ReferenceTool: View {
    @Environment(AppModel.self) private var model
    @State private var table: Int32 = 0
    @State private var query = ""

    var body: some View {
        Segments(title: "Table", options: ["HTTP", "Ports", "Signals", "Exit codes"], selection: $table)
        let entries = searchReference(table: table, query: query)
        Section {
            ForEach(entries, id: \.code) { entry in
                Button { model.copy("\(entry.code) \(entry.name)") } label: {
                    HStack(alignment: .firstTextBaseline, spacing: 14) {
                        Text(entry.code)
                            .font(.callout.monospaced().weight(.semibold))
                            .foregroundStyle(tint(entry.code))
                            .frame(width: table == 1 ? 88 : 56, alignment: .leading)
                        VStack(alignment: .leading, spacing: 1) {
                            Text(entry.name).font(.body.weight(.medium))
                            Text(entry.detail).font(.footnote).foregroundStyle(.secondary)
                        }
                        Spacer(minLength: 0)
                    }
                    .contentShape(.rect)
                }
                .buttonStyle(.plain)
            }
        }
        .searchable(text: $query, placement: .navigationBarDrawer(displayMode: .always), prompt: "Code, name or description")
        if entries.isEmpty { ContentUnavailableView.search(text: query).listRowBackground(Color.clear) }
    }

    private func tint(_ code: String) -> Color {
        guard table == 0, let status = UInt16(code) else { return ToolCategory.network.color }
        return statusColor(status)
    }
}

private func statusColor(_ status: UInt16) -> Color {
    switch status {
    case 500...: .red
    case 400..<500: .orange
    case 300..<400: .blue
    default: .green
    }
}

// MARK: HTTP Client

struct HttpTool: View {
    private struct Header: Identifiable {
        let id = UUID()
        var name = ""
        var value = ""
    }

    @Environment(AppModel.self) private var model
    @State private var method: Int32 = 0
    @State private var url: String
    @State private var headers: [Header]
    @State private var bodyText = ""
    @State private var importError: String?
    @State private var responseView: Int32 = 0
    @State private var job = Job<HttpResponse>()

    private static let methods = ["GET", "POST", "PUT", "DELETE", "PATCH", "HEAD"]

    init(_ prefill: Prefill?) {
        _url = State(initialValue: "https://httpbin.org/get")
        _headers = State(initialValue: [Header(name: "Accept", value: "application/json")])
        guard let prefill else { return }
        if prefill.mode == 1 {
            do {
                let request = try importCurl(command: prefill.text)
                _method = State(initialValue: request.method)
                _url = State(initialValue: request.url)
                _headers = State(initialValue: Self.parse(request.headers))
                _bodyText = State(initialValue: request.body)
            } catch {
                _importError = State(initialValue: error.reason)
            }
        } else {
            _url = State(initialValue: prefill.text)
        }
    }

    var body: some View {
        InputSection(title: "Request", text: $url, prompt: "https://api.example.com/v1", lines: 1...1, keyboard: .URL, submitLabel: .send, onSubmit: send) {
            MenuRow(title: "Method", options: Self.methods, selection: $method)
        }
        Section {
            ForEach($headers) { $header in
                HStack(spacing: 10) {
                    CodeText(text: $header.name, prompt: "Name").frame(maxWidth: 130)
                    Divider()
                    CodeText(text: $header.value, prompt: "Value")
                }
            }
            .onDelete { headers.remove(atOffsets: $0) }
            Button("Add header", systemImage: "plus") { withAnimation { headers.append(Header()) } }
        } header: {
            Text("Headers")
        } footer: {
            if !headers.isEmpty { Text("Swipe a header to remove it.") }
        }
        // GET and HEAD carry no body.
        if method != 0 && method != 5 {
            InputSection("Body", text: $bodyText, prompt: "{\"key\": \"value\"}", lines: 3...10)
        }
        if let importError { Section { Notice(text: importError) } }
        RunButton(title: "Send request", symbol: "paperplane.fill", running: job.running, enabled: !url.isEmpty, stop: job.stop, action: send)
        response
        Section {
            HStack {
                Label("Import a cURL command", systemImage: "square.and.arrow.down")
                Spacer()
                PasteButton(payloadType: String.self) { items in
                    let command = items.first ?? ""
                    Task { @MainActor in load(command) }
                }
                .labelStyle(.iconOnly)
                .buttonBorderShape(.capsule)
            }
            Button("Copy as cURL", systemImage: "terminal") { model.copy(exportCurl(request: request)) }
                .accessibilityIdentifier("copy-curl")
        } header: {
            Text("cURL")
        }
    }

    @ViewBuilder private var response: some View {
        if let error = job.error { Section { Notice(text: error) } }
        if let r = job.output {
            Section("Response") {
                HStack(spacing: 12) {
                    Text(verbatim: "\(r.status)")
                        .font(.title.monospacedDigit().weight(.bold))
                        .foregroundStyle(statusColor(r.status))
                        .accessibilityIdentifier("status")
                    Text(r.statusText).font(.headline)
                    Spacer()
                }
                Stats(items: [
                    Stat(caption: "total", value: "\(r.totalMs) ms"),
                    Stat(caption: "first byte", value: "\(r.firstByteMs) ms"),
                    Stat(caption: "size", value: r.size.formatted(.byteCount(style: .binary))),
                ])
                if let target = r.redirectedTo { Notice(kind: .info, text: "Redirected to \(target)") }
                if r.truncated { Notice(kind: .warning, text: "Large response: only the beginning is shown.") }
            }
            Segments(title: "Show", options: ["Body", "Headers"], selection: $responseView)
            if responseView == 1 {
                ValueRows(rows: r.headers)
            } else if r.body.isEmpty {
                Section { Text("Empty body").foregroundStyle(.secondary) }
            } else {
                OutputSection(title: r.contentType.isEmpty ? "Response body" : r.contentType, text: r.body)
            }
        }
    }

    private var request: HttpRequest {
        let lines = headers.filter { !$0.name.isEmpty }.map { "\($0.name): \($0.value)" }.joined(separator: "\n")
        return HttpRequest(method: method, url: url, headers: lines, body: method == 0 || method == 5 ? "" : bodyText)
    }

    private func send() {
        guard !url.isEmpty else { return }
        let request = request
        job.start(blocking: { try sendRequest(request: request) })
    }

    private func load(_ command: String) {
        do {
            let request = try importCurl(command: command)
            (method, url, bodyText) = (request.method, request.url, request.body)
            headers = Self.parse(request.headers)
            importError = nil
        } catch {
            importError = error.reason
        }
    }

    private static func parse(_ lines: String) -> [Header] {
        lines.split(separator: "\n").map { line in
            let parts = line.split(separator: ":", maxSplits: 1).map { $0.trimmingCharacters(in: .whitespaces) }
            return Header(name: parts.first ?? "", value: parts.count > 1 ? parts[1] : "")
        }
    }
}

// MARK: LAN Scout

struct LanTool: View {
    private enum Found: Sendable {
        case hosts([LanHost], tried: UInt32)
        case ports([LanPort], host: String)
    }

    @Environment(AppModel.self) private var model
    @State private var network: LocalNetwork?
    @State private var looked = false
    @State private var mode: Int32
    @State private var target: String
    @State private var ports = "22, 80, 443, 3000-3010, 8000-8100"
    @State private var speed: Int32 = 1
    @State private var showClosed = false
    @State private var job = Job<Found>()

    init(_ prefill: Prefill?) {
        _mode = State(initialValue: prefill == nil ? 0 : 1)
        _target = State(initialValue: prefill?.text ?? "")
    }

    var body: some View {
        Section("This network") {
            if let network {
                LabeledContent("iPhone") { Text(verbatim: "\(network.address)/\(network.prefix)").monospaced() }
                LabeledContent("Router") { Text(network.gateway).monospaced() }
                if !network.dnsServers.isEmpty {
                    LabeledContent("DNS") { Text(network.dnsServers.joined(separator: "\n")).monospaced() }
                }
            } else {
                Label(looked ? "Not connected to Wi-Fi" : "Looking…", systemImage: looked ? "wifi.slash" : "wifi")
                    .foregroundStyle(.secondary)
            }
        }
        .task { await refresh() }
        Segments(title: "Look for", options: ["Hosts", "Services", "Ports"], selection: $mode)
        if mode != 0 {
            InputSection("Target host", text: $target, prompt: "192.168.1.10", lines: 1...1, keyboard: .URL)
        }
        if mode == 2 {
            InputSection("Ports and ranges, up to 1024", text: $ports, prompt: "22, 80, 8000-8100", lines: 1...1, keyboard: .numbersAndPunctuation)
        }
        Section { MenuRow(title: "Speed", options: ["Fast", "Balanced", "Thorough"], selection: $speed) }
        RunButton(
            title: mode == 0 ? "Find hosts" : "Scan", symbol: "dot.radiowaves.left.and.right",
            running: job.running, enabled: mode == 0 || !target.isEmpty, stop: job.stop, action: begin
        )
        results
    }

    @ViewBuilder private var results: some View {
        if let error = job.error { Section { Notice(text: error) } }
        switch job.output {
        case .hosts(let hosts, let tried):
            Section {
                ForEach(hosts, id: \.ip) { hostRow($0) }
            } header: {
                Text("\(hosts.count) of \(tried) addresses answered")
            } footer: {
                if hosts.allSatisfy(\.isSelf) {
                    Text("Nothing else found? Allow Local Network for DevKit in iOS Settings, Privacy & Security.")
                }
            }
        case .ports(let all, let host):
            let open = all.filter(\.isOpen)
            Section {
                ForEach(showClosed ? all : open, id: \.port) { portRow($0, host: host) }
                Toggle("Show closed ports", isOn: $showClosed)
            } header: {
                Text("\(open.count) of \(all.count) ports open on \(host)")
            }
        case nil: EmptyView()
        }
    }

    private func hostRow(_ host: LanHost) -> some View {
        Button {
            target = host.ip
            mode = 1
            begin()
        } label: {
            HStack {
                VStack(alignment: .leading, spacing: 3) {
                    HStack(spacing: 8) {
                        Text(host.ip).font(.callout.monospaced().weight(.medium))
                        if host.isGateway { Badge(text: "router", color: .blue) }
                        if host.isSelf { Badge(text: "this iPhone", color: ToolCategory.network.color) }
                    }
                    Text(host.openPorts.isEmpty ? "\(host.latencyMs) ms, no common port open" : "\(host.latencyMs) ms, open: \(host.openPorts)")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }
                Spacer()
                Image(systemName: "magnifyingglass").foregroundStyle(.tertiary)
            }
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .accessibilityHint("Scans this host")
        .accessibilityIdentifier("host")
        .contextMenu { Button("Copy address", systemImage: "doc.on.doc") { model.copy(host.ip) } }
    }

    @ViewBuilder private func portRow(_ port: LanPort, host: String) -> some View {
        let label = HStack(spacing: 14) {
            Text(verbatim: "\(port.port)")
                .font(.callout.monospaced().weight(.semibold))
                .foregroundStyle(port.isOpen ? AnyShapeStyle(Color.green) : AnyShapeStyle(.tertiary))
                .frame(width: 58, alignment: .leading)
            VStack(alignment: .leading, spacing: 1) {
                Text(port.service).font(.body.weight(.medium))
                Text(port.isOpen ? "\(port.detail), \(port.latencyMs) ms" : port.detail).font(.footnote).foregroundStyle(.secondary)
            }
        }
        // An IPv6 address needs brackets before a port.
        let address = host.contains(":") ? "[\(host)]" : host
        if port.isOpen && port.speaksTls {
            NavigationLink(value: Route(tool: 19, prefill: Prefill(text: "\(address):\(port.port)"))) { label }
        } else if port.isOpen && port.speaksHttp {
            NavigationLink(value: Route(tool: 17, prefill: Prefill(text: "http://\(address):\(port.port)/"))) { label }
        } else {
            label
        }
    }

    private func refresh() async {
        network = await LocalNetwork.current()
        looked = true
        if target.isEmpty { target = network?.gateway ?? "" }
    }

    private func begin() {
        let timeout: UInt64 = [300, 600, 1500][Int(speed)]
        if mode == 0 {
            job.start {
                guard let net = await LocalNetwork.current() else {
                    throw ToolError.Failed(reason: "Not connected to a local network. Join a Wi-Fi network first.")
                }
                return try await offMain {
                    let hosts = try discoverHosts(deviceIp: net.address, prefix: net.prefix, gateway: net.gateway, timeoutMs: timeout)
                    return .hosts(hosts, tried: sweepSize(deviceIp: net.address, prefix: net.prefix))
                }
            }
        } else {
            let (host, spec) = (target.trimmingCharacters(in: .whitespaces), mode == 2 ? ports : nil)
            job.start(blocking: { .ports(try scanPorts(host: host, ports: spec, timeoutMs: timeout), host: host) })
        }
    }
}

// MARK: TLS Inspector

struct TlsTool: View {
    @State private var target: String
    @State private var job = Job<TlsReport>()
    private let startsAtOnce: Bool

    init(_ prefill: Prefill?) {
        _target = State(initialValue: prefill?.text ?? "github.com")
        startsAtOnce = prefill != nil
    }

    var body: some View {
        InputSection(title: "Host, optionally with port", text: $target, prompt: "example.com:443", lines: 1...1, keyboard: .URL, submitLabel: .go, onSubmit: inspect) {
            Presets(values: ["github.com", "expired.badssl.com", "self-signed.badssl.com"], selection: $target)
        }
        .onFirstAppear { if startsAtOnce { inspect() } }
        RunButton(title: "Inspect", symbol: "checkmark.shield.fill", running: job.running, enabled: !target.isEmpty, stop: job.stop, action: inspect)
        if let error = job.error { Section { Notice(text: error) } }
        if let report = job.output {
            Section { verdict(report) }
            ValueRows(title: "Connection", rows: report.rows)
            Section("Certificate chain") {
                ForEach(Array(report.chain.enumerated()), id: \.offset) { index, certificate in
                    CertificateRow(certificate: certificate, expanded: index == 0)
                }
            }
        }
    }

    private func verdict(_ r: TlsReport) -> Notice {
        if !r.trusted { return Notice(text: "Not trusted: \(r.verifyError)") }
        if !r.hostnameMatches { return Notice(text: "The certificate is not valid for \(r.host).") }
        return Notice(kind: .success, text: "\(r.host) is trusted and the certificate matches.")
    }

    private func inspect() {
        guard !target.isEmpty else { return }
        let target = target
        job.start(blocking: { try inspectTls(target: target) })
    }
}

private struct CertificateRow: View {
    var certificate: TlsCertificate
    @State var expanded: Bool

    var body: some View {
        DisclosureGroup(isExpanded: $expanded) {
            ForEach(certificate.rows, id: \.label) { ValueRow(label: $0.label, value: $0.value) }
        } label: {
            VStack(alignment: .leading, spacing: 5) {
                Text(certificate.name).font(.headline)
                HStack {
                    let days = certificate.daysLeft
                    Badge(
                        text: days < 0 ? "expired \(-days) days ago" : "\(days) days left",
                        color: days < 0 ? .red : days < 21 ? .orange : .green
                    )
                    if certificate.isCa { Badge(text: "CA") }
                }
            }
        }
    }
}

// MARK: DNS Lookup

struct DnsTool: View {
    @Environment(AppModel.self) private var model
    @State private var domain: String
    @State private var kind: Int32 = 0
    @State private var server = "1.1.1.1"
    @State private var ownServers: [String] = []
    @State private var job = Job<DnsReport>()
    private let startsAtOnce: Bool

    init(_ prefill: Prefill?) {
        _domain = State(initialValue: prefill?.text ?? "example.com")
        startsAtOnce = prefill != nil
    }

    var body: some View {
        InputSection("Domain or IP address", text: $domain, prompt: "example.com", lines: 1...1, keyboard: .URL, submitLabel: .search, onSubmit: look)
            .onFirstAppear { if startsAtOnce { look() } }
        Section {
            MenuRow(title: "Records", options: ["Common", "A", "AAAA", "CNAME", "MX", "NS", "TXT", "SOA", "CAA"], selection: $kind)
            Picker("Server", selection: $server) {
                Text("Cloudflare").tag("1.1.1.1")
                Text("Google").tag("8.8.8.8")
                Text("Quad9").tag("9.9.9.9")
                ForEach(ownServers, id: \.self) { Text("This network, \($0)").tag($0) }
            }
        }
        .task {
            let known = ["1.1.1.1", "8.8.8.8", "9.9.9.9"]
            ownServers = (await LocalNetwork.current()?.dnsServers ?? []).filter { !known.contains($0) }
        }
        RunButton(title: "Look up", symbol: "magnifyingglass", running: job.running, enabled: !domain.isEmpty, stop: job.stop, action: look)
        if let error = job.error { Section { Notice(text: error) } }
        if let report = job.output {
            Section("\(report.records.count) records from \(report.server) in \(report.elapsedMs) ms") {
                ForEach(Array(report.records.enumerated()), id: \.offset) { _, record in
                    Button { model.copy(record.value) } label: {
                        VStack(alignment: .leading, spacing: 5) {
                            HStack {
                                Badge(text: record.kind, color: ToolCategory.network.color)
                                Text(record.name).font(.footnote).foregroundStyle(.secondary).lineLimit(1)
                                Spacer()
                                Text(Duration.seconds(record.ttlSeconds).formatted(.units(width: .narrow, maximumUnitCount: 1)))
                                    .font(.footnote)
                                    .foregroundStyle(.secondary)
                            }
                            Text(record.value).font(.callout.monospaced())
                        }
                        .contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                    .accessibilityHint("Copies the value")
                    .accessibilityIdentifier("record")
                }
            }
        }
    }

    private func look() {
        guard !domain.isEmpty else { return }
        let (domain, kind, server) = (domain, kind, server)
        job.start(blocking: { try lookupDns(target: domain, kind: kind, server: server) })
    }
}

extension View {
    /// Once per screen, not again when a screen on top of it closes.
    func onFirstAppear(_ action: @escaping () -> Void) -> some View { modifier(FirstAppear(action: action)) }
}

private struct FirstAppear: ViewModifier {
    var action: () -> Void
    @State private var done = false

    func body(content: Content) -> some View {
        content.onAppear {
            if !done { done = true; action() }
        }
    }
}
