// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

struct ColorTool: View {
    @State private var text: String

    init(_ prefill: Prefill?) { _text = State(initialValue: prefill?.text ?? "#2C7A66") }

    var body: some View {
        let result = text.isEmpty ? nil : Result { try convertColor(text: text) }
        if case .success(let color) = result {
            Section {
                Text(color.hex)
                    .font(.title.monospaced().weight(.semibold))
                    .foregroundStyle(readable(on: color.rgb))
                    .frame(maxWidth: .infinity, minHeight: 140)
                    .listRowBackground(Color(rgb: color.rgb))
                    .accessibilityIdentifier("swatch")
            }
        }
        InputSection(title: "Any color format", text: $text, prompt: "#2C7A66, rgb(44, 122, 102), hsl(…)", lines: 1...1) {
            ColorPicker("Pick a color", selection: colorBinding($text), supportsOpacity: false)
        }
        Outcome(result: result) { color in
            Section {
                HStack(spacing: 6) {
                    ForEach(color.shades, id: \.self) { shade in
                        Button { text = hexName(shade) } label: {
                            RoundedRectangle(cornerRadius: 10, style: .continuous)
                                .fill(Color(rgb: shade))
                                .strokeBorder(.separator, lineWidth: 0.5)
                                .frame(height: 52)
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel(hexName(shade))
                    }
                }
            } header: {
                Text("Shades")
            } footer: {
                Text("Tap a shade to use it.")
            }
            ValueRows(title: "Formats", rows: color.rows)
            Section {
                NavigationLink(value: Route(tool: 13, prefill: Prefill(text: color.hex))) {
                    Label("Check its contrast", systemImage: "circle.lefthalf.filled")
                }
            }
        }
    }

    private func readable(on rgb: UInt32) -> Color {
        let white = try? checkContrast(foreground: "#FFFFFF", background: hexName(rgb))
        return white?.checks.first?.pass == true ? .white : .black
    }
}

/// A color picker over a text field that accepts any notation.
@MainActor private func colorBinding(_ text: Binding<String>) -> Binding<Color> {
    Binding { Color(rgb: parseRgb(text: text.wrappedValue) ?? 0) } set: { text.wrappedValue = $0.hex }
}

struct ContrastTool: View {
    @State private var foreground = "#FFFFFF"
    @State private var background: String

    init(_ prefill: Prefill?) { _background = State(initialValue: prefill?.text ?? "#2C7A66") }

    var body: some View {
        let result = foreground.isEmpty || background.isEmpty ? nil : Result {
            try checkContrast(foreground: foreground, background: background)
        }
        if case .success(let contrast) = result {
            Section {
                VStack(alignment: .leading, spacing: 8) {
                    Text(contrast.ratio).font(.system(size: 40, weight: .semibold, design: .monospaced)).accessibilityIdentifier("ratio")
                    Text("Large text at 24 points").font(.system(size: 24, weight: .bold))
                    Text("Body text at 15 points. Can you read this comfortably at arm's length?").font(.system(size: 15))
                }
                .foregroundStyle(Color(rgb: parseRgb(text: foreground) ?? 0))
                .padding(.vertical, 8)
                .frame(maxWidth: .infinity, alignment: .leading)
                .listRowBackground(Color(rgb: parseRgb(text: background) ?? 0xFFFFFF))
            }
        }
        InputSection(title: "Text color", text: $foreground, prompt: "#FFFFFF", lines: 1...1) {
            ColorPicker("Pick a color", selection: colorBinding($foreground), supportsOpacity: false)
        }
        InputSection(title: "Background color", text: $background, prompt: "#2C7A66", lines: 1...1) {
            ColorPicker("Pick a color", selection: colorBinding($background), supportsOpacity: false)
            Button("Swap colors", systemImage: "arrow.up.arrow.down") { (foreground, background) = (background, foreground) }
        }
        Outcome(result: result) { contrast in
            Section("WCAG 2.1") {
                ForEach(contrast.checks, id: \.label) { check in
                    HStack {
                        VStack(alignment: .leading, spacing: 1) {
                            Text(check.label)
                            Text(check.requirement).font(.footnote).foregroundStyle(.secondary)
                        }
                        Spacer()
                        Badge(text: check.pass ? "Pass" : "Fail", color: check.pass ? .green : .red)
                    }
                    .accessibilityElement(children: .combine)
                }
            }
        }
    }
}

struct QrTool: View {
    @State private var kind: Int32 = 0
    @State private var text: String
    @State private var network = ""
    @State private var password = ""
    @State private var security: Int32 = 0
    @State private var hidden = false
    @State private var secret = ""
    @State private var issuer = "DevKit"
    @State private var account = ""

    init(_ prefill: Prefill?) {
        _text = State(initialValue: prefill?.text ?? "https://github.com/M-Tre-Consulting/devkit")
    }

    var body: some View {
        Segments(title: "Kind", options: ["Text or link", "Wi-Fi", "2FA code"], selection: $kind)
        Outcome(result: code) { QrImageSection(code: $0) }
        switch kind {
        case 1:
            InputSection("Network name", text: $network, prompt: "Office", lines: 1...1)
            if security != 2 { InputSection("Password", text: $password, lines: 1...1) }
            Section {
                MenuRow(title: "Security", options: ["WPA", "WEP", "Open"], selection: $security)
                Toggle("Hidden network", isOn: $hidden)
            }
        case 2:
            if !secret.isEmpty { TotpSection(secret: secret) }
            InputSection("Secret key", text: $secret, prompt: "JBSWY3DPEHPK3PXP", lines: 1...1)
            InputSection("Service", text: $issuer, prompt: "GitHub", lines: 1...1)
            InputSection("Account", text: $account, prompt: "ada@example.com", lines: 1...1)
        default:
            InputSection("Text or link", text: $text, prompt: "https://…", lines: 2...8)
        }
        if kind != 0, case .success(let code) = code { OutputSection(title: "Encoded content", text: code.payload) }
    }

    private var code: Result<QrCode, Error>? {
        switch kind {
        case 1: network.isEmpty ? nil : Result { try qrWifi(network: network, password: password, security: security, hidden: hidden) }
        case 2: secret.isEmpty ? nil : Result { try qrTotp(issuer: issuer, account: account, secret: secret) }
        default: text.isEmpty ? nil : Result { try qrText(text: text) }
        }
    }
}

private struct QrImageSection: View {
    var code: QrCode

    var body: some View {
        if let image = picture {
            Section {
                Image(uiImage: image)
                    .interpolation(.none)
                    .resizable()
                    .scaledToFit()
                    .frame(maxWidth: 260)
                    .clipShape(.rect(cornerRadius: 20, style: .continuous))
                    .padding(.vertical, 8)
                    .frame(maxWidth: .infinity)
                    .listRowSeparator(.hidden)
                    .accessibilityLabel("QR code")
                    .accessibilityIdentifier("qr")
                ShareLink(
                    item: Image(uiImage: image),
                    preview: SharePreview("QR code", image: Image(uiImage: image))
                ) {
                    Label("Share or save the image", systemImage: "square.and.arrow.up")
                }
            }
        }
    }

    /// Black on white in both themes, with the four-module margin scanners expect.
    private var picture: UIImage? {
        let quiet = 4, scale = 16, size = Int(code.size)
        let side = CGFloat((size + 2 * quiet) * scale)
        let format = UIGraphicsImageRendererFormat()
        format.scale = 1
        format.opaque = true
        return UIGraphicsImageRenderer(size: CGSize(width: side, height: side), format: format).image { context in
            UIColor.white.setFill()
            context.fill(CGRect(x: 0, y: 0, width: side, height: side))
            UIColor.black.setFill()
            for (i, module) in code.modules.enumerated() where module == 1 {
                context.fill(CGRect(x: (i % size + quiet) * scale, y: (i / size + quiet) * scale, width: scale, height: scale))
            }
        }
    }
}

private struct TotpSection: View {
    @Environment(AppModel.self) private var model
    var secret: String

    var body: some View {
        TimelineView(.periodic(from: .now, by: 1)) { _ in
            if let totp = totpCode(secret: secret) {
                Button { model.copy(totp.code) } label: {
                    HStack {
                        Text(totp.code)
                            .font(.largeTitle.monospaced().weight(.semibold))
                            .contentTransition(.numericText())
                        Spacer()
                        Gauge(value: Double(totp.secondsLeft), in: 0...30) {} currentValueLabel: { Text("\(totp.secondsLeft)") }
                            .gaugeStyle(.accessoryCircularCapacity)
                            .tint(totp.secondsLeft <= 5 ? .red : .accentColor)
                            .scaleEffect(0.8)
                    }
                    .contentShape(.rect)
                }
                .accessibilityLabel(totp.code)
                .accessibilityValue("\(totp.secondsLeft) seconds left")
                .accessibilityIdentifier("totp")
                .buttonStyle(.plain)
                .accessibilityHint("Copies the code")
            }
        }
    }
}
