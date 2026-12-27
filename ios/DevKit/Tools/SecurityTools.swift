// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

struct HashTool: View {
    @State private var source: Int32 = 0
    @State private var text: String
    @State private var algorithm: Int32
    @State private var expected = ""
    @State private var picking = false
    @State private var file: URL?
    @State private var job = Job<Digest>()

    init(_ prefill: Prefill?, algorithm: Int32) {
        _text = State(initialValue: prefill?.text ?? "")
        _algorithm = State(initialValue: algorithm)
    }

    var body: some View {
        Segments(title: "Source", options: ["Text", "File"], selection: $source)
        Section { MenuRow(title: "Algorithm", options: hashNames, selection: $algorithm) }
        if source == 0 {
            InputSection("Text", text: $text, prompt: "Type or paste the text to hash")
            Outcome(result: text.isEmpty ? nil : Result { try hashText(text: text, algorithm: algorithm) }) { digest($0) }
        } else {
            Section {
                Button(file?.lastPathComponent ?? "Choose a file", systemImage: "doc") { picking = true }
                if job.running {
                    HStack(spacing: 10) {
                        ProgressView()
                        Text("Reading the file").foregroundStyle(.secondary)
                    }
                }
            } footer: {
                Text("The file is read on this iPhone and never leaves it.")
            }
            .fileImporter(isPresented: $picking, allowedContentTypes: [.data]) { picked in
                guard case .success(let url) = picked else { return }
                file = url
                hashFile()
            }
            .onChange(of: algorithm) { hashFile() }
            if let error = job.error { Section { Notice(text: error) } }
            if let output = job.output { digest(output) }
        }
    }

    @ViewBuilder private func digest(_ digest: Digest) -> some View {
        ValueRows(title: hashNames[Int(algorithm)], rows: [
            Row(label: "Hex", value: digest.hex), Row(label: "Base64", value: digest.base64),
        ])
        InputSection(title: "Compare with", text: $expected, prompt: "Paste a hex or Base64 checksum", lines: 1...1) {
            if !expected.isEmpty {
                let same = expected.lowercased() == digest.hex || expected == digest.base64
                Notice(kind: same ? .success : .error, text: same ? "The digests match." : "The digests are different.")
            }
        }
    }

    private func hashFile() {
        guard let file else { return }
        let algorithm = algorithm
        job.start(blocking: {
            let access = file.startAccessingSecurityScopedResource()
            defer { if access { file.stopAccessingSecurityScopedResource() } }
            return try DevKit.hashFile(path: file.path(percentEncoded: false), algorithm: algorithm)
        })
    }
}

struct UuidTool: View {
    @Environment(AppModel.self) private var model
    @State private var version: Int32
    @State private var count = 5
    @State private var uppercase = false
    @State private var hyphens = true
    @State private var result: Result<[String], Error>?

    init(version: Int32) { _version = State(initialValue: version) }

    private struct Options: Equatable {
        var version: Int32, count: Int, uppercase: Bool, hyphens: Bool
    }

    var body: some View {
        Segments(title: "Version", options: uuidNames, selection: $version)
        Section {
            Stepper("How many: \(count)", value: $count, in: 1...50)
            Toggle("Uppercase", isOn: $uppercase)
            Toggle("Hyphens", isOn: $hyphens)
        }
        .onChange(of: Options(version: version, count: count, uppercase: uppercase, hyphens: hyphens), initial: true) { generate() }
        Outcome(result: result) { ids in
            Section {
                ForEach(ids, id: \.self) { id in
                    Button { model.copy(id) } label: {
                        Text(id)
                            .font(.footnote.monospaced())
                            .lineLimit(1)
                            .minimumScaleFactor(0.7)
                            .frame(maxWidth: .infinity, alignment: .leading)
                            .contentShape(.rect)
                    }
                    .buttonStyle(.plain)
                    .accessibilityIdentifier("uuid")
                }
            } header: {
                HStack {
                    Text("Tap to copy")
                    Spacer()
                    Button("New", systemImage: "arrow.clockwise") { generate() }.font(.subheadline)
                    Button("Copy all", systemImage: "doc.on.doc") { model.copy(ids.joined(separator: "\n")) }.font(.subheadline)
                }
            }
        }
    }

    private func generate() {
        result = Result { try generateUuids(version: version, count: UInt32(count), uppercase: uppercase, hyphens: hyphens) }
    }
}

struct JwtTool: View {
    @State private var token: String

    init(_ prefill: Prefill?) { _token = State(initialValue: prefill?.text ?? "") }

    var body: some View {
        InputSection("Token", text: $token, prompt: "eyJhbGciOi…", lines: 3...8)
        if token.isEmpty {
            Hint(symbol: "key.horizontal", title: "Paste a JWT", text: "It is decoded on this iPhone and never leaves it. The signature is shown but not verified.")
        }
        Outcome(result: token.isEmpty ? nil : Result { try decodeJwt(token: token) }) { jwt in
            Section { expiry(jwt) }
            OutputSection(title: "Payload", text: jwt.payload)
            OutputSection(title: "Header, \(jwt.algorithm)", text: jwt.header)
            OutputSection(title: "Signature, not verified", text: jwt.signature)
        }
    }

    private func expiry(_ jwt: JwtResult) -> Notice {
        switch jwt.expiry {
        case .valid: Notice(kind: .success, text: "Not expired, \(jwt.expires)")
        case .expired: Notice(kind: .error, text: "Expired, \(jwt.expires)")
        case .never: Notice(kind: .info, text: "This token never expires")
        case .unknown: Notice(kind: .info, text: "Expiry unknown")
        }
    }
}

struct ChmodTool: View {
    @State private var mode: UInt32
    @State private var octal: String

    init(_ prefill: Prefill?) {
        let text = prefill?.text ?? "755"
        _octal = State(initialValue: text)
        _mode = State(initialValue: parseChmod(text: text) ?? 0o755)
    }

    var body: some View {
        Section {
            Grid(horizontalSpacing: 8, verticalSpacing: 8) {
                GridRow {
                    Text("").frame(width: 58)
                    ForEach(["Read", "Write", "Execute"], id: \.self) {
                        Text($0).font(.footnote).foregroundStyle(.secondary)
                    }
                }
                ForEach(Array(["Owner", "Group", "Others"].enumerated()), id: \.offset) { row, scope in
                    GridRow {
                        Text(scope).font(.subheadline.weight(.medium)).frame(width: 58, alignment: .leading)
                        ForEach(0..<3) { column in
                            cell(["r", "w", "x"][column], "\(scope) \(["read", "write", "execute"][column])", bit: 8 - row * 3 - column)
                        }
                    }
                }
                GridRow {
                    Text("Special").font(.subheadline.weight(.medium)).frame(width: 58, alignment: .leading)
                    ForEach(0..<3) { column in
                        let name = ["setuid", "setgid", "sticky"][column]
                        cell(name, name, bit: 11 - column)
                    }
                }
            }
            .padding(.vertical, 4)
            .sensoryFeedback(.selection, trigger: mode)
        }
        InputSection(title: "Octal", text: $octal, prompt: "755", lines: 1...1, keyboard: .numberPad) {
            if parseChmod(text: octal) == nil, !octal.isEmpty {
                Notice(text: "Use three or four digits from 0 to 7.")
            }
            Presets(values: ["755", "644", "600", "700", "775", "777", "1777", "4755"], selection: $octal)
        }
        .onChange(of: octal) { if let parsed = parseChmod(text: octal) { mode = parsed } }
        ValueRows(title: "Result", rows: chmodRows(mode: mode))
    }

    private func cell(_ letter: String, _ name: String, bit: UInt32.Stride) -> some View {
        let on = mode >> UInt32(bit) & 1 == 1
        return Button {
            mode ^= 1 << UInt32(bit)
            let digits = String(mode, radix: 8)
            octal = String(repeating: "0", count: max(0, 3 - digits.count)) + digits
        } label: {
            Text(letter)
                .font(.callout.monospaced().weight(.semibold))
                .lineLimit(1)
                .minimumScaleFactor(0.7)
                .frame(maxWidth: .infinity, minHeight: 46)
                .foregroundStyle(on ? AnyShapeStyle(.white) : AnyShapeStyle(.secondary))
                .background(
                    on ? AnyShapeStyle(ToolCategory.security.color.gradient) : AnyShapeStyle(.fill.tertiary),
                    in: .rect(cornerRadius: 12, style: .continuous)
                )
        }
        .buttonStyle(.plain)
        .accessibilityLabel(name)
        .accessibilityAddTraits(on ? .isSelected : [])
        .accessibilityIdentifier("chmod-\(bit)")
    }
}

struct PasswordTool: View {
    @Environment(AppModel.self) private var model
    @State private var request = SecretRequest(kind: 0, length: 20, upper: true, digits: true, symbols: true, avoidAmbiguous: true)
    /// Each kind remembers its own length: characters, words, bytes.
    @State private var lengths = [20.0, 5, 32, 32]
    @State private var result: Result<Secret, Error>?

    var body: some View {
        Section {
            if case .success(let secret) = result {
                VStack(spacing: 14) {
                    Text(secret.value)
                        .font(.title3.monospaced().weight(.medium))
                        .multilineTextAlignment(.center)
                        .textSelection(.enabled)
                        .frame(maxWidth: .infinity, minHeight: 60)
                        .accessibilityIdentifier("secret")
                    HStack(spacing: 5) {
                        ForEach(0..<4) { step in
                            Capsule()
                                .fill(step <= Int(secret.strength) ? AnyShapeStyle(color(secret.strength)) : AnyShapeStyle(.fill.tertiary))
                                .frame(height: 5)
                        }
                    }
                    .accessibilityHidden(true)
                    Text("\(["Weak", "Fair", "Strong", "Excellent"][Int(secret.strength)]), \(secret.entropyBits) bits of entropy")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }
                .padding(.vertical, 8)
                .listRowSeparator(.hidden)
            } else if case .failure(let error) = result {
                Notice(text: error.reason)
            }
            HStack {
                Button("Generate", systemImage: "arrow.clockwise") { generate() }.accessibilityIdentifier("generate")
                Spacer()
                Button("Copy", systemImage: "doc.on.doc") {
                    if case .success(let secret) = result { model.copy(secret.value) }
                }
            }
            .buttonStyle(.borderless)
        }
        .onChange(of: request, initial: true) { generate() }
        Segments(title: "Kind", options: ["Password", "Phrase", "Hex", "Base64"], selection: $request.kind)
            .onChange(of: request.kind) { request.length = UInt32(lengths[Int(request.kind)]) }
        Section {
            let kind = Int(request.kind)
            VStack(alignment: .leading) {
                LabeledContent(["Characters", "Words", "Random bytes", "Random bytes"][kind], value: "\(request.length)")
                Slider(value: Binding { lengths[kind] } set: {
                    lengths[kind] = $0
                    request.length = UInt32($0)
                }, in: kind == 1 ? 3...12 : 8...64, step: 1)
            }
            if kind == 0 {
                Toggle("Uppercase letters", isOn: $request.upper)
                Toggle("Numbers", isOn: $request.digits)
                Toggle("Symbols", isOn: $request.symbols)
                Toggle(isOn: $request.avoidAmbiguous) {
                    Text("Avoid look-alikes")
                    Text("Leaves out I, l, 1, O, o, 0 and |")
                }
            }
        }
    }

    private func color(_ strength: Int32) -> Color {
        [.red, .orange, .green, .green][Int(strength)]
    }

    private func generate() {
        result = Result { try generateSecret(request: request) }
    }
}
