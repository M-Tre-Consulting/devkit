// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

struct Base64Tool: View {
    @State private var text: String
    @State private var mode: Int32
    @State private var urlSafe = false
    @State private var padding = true

    init(_ prefill: Prefill?) {
        _text = State(initialValue: prefill?.text ?? "")
        _mode = State(initialValue: prefill?.mode ?? 0)
    }

    var body: some View {
        let result = text.isEmpty ? nil : Result { try base64Convert(text: text, encode: mode == 0, urlSafe: urlSafe, padding: padding) }
        Segments(title: "Direction", options: ["Encode", "Decode"], selection: $mode.carrying(result, into: $text))
        InputSection(mode == 0 ? "Text" : "Base64", text: $text, prompt: mode == 0 ? "Type or paste text" : "SGVsbG8=")
        Outcome(result: result) { OutputSection(title: mode == 0 ? "Base64 result" : "Decoded text", text: $0) }
        Section {
            Toggle(isOn: $urlSafe) {
                Text("URL-safe alphabet")
                Text("Uses - and _ instead of + and /")
            }
            if mode == 0 {
                Toggle(isOn: $padding) {
                    Text("Padding")
                    Text("Ends with = to a multiple of four")
                }
            }
        }
    }
}

extension Binding where Value == Int32 {
    /// Changing direction makes the last result the new input, so a conversion can be undone.
    func carrying(_ result: Result<String, Error>?, into text: Binding<String>) -> Binding<Int32> {
        Binding {
            wrappedValue
        } set: { new in
            guard new != wrappedValue else { return }
            if case .success(let output) = result, !output.isEmpty { text.wrappedValue = output }
            wrappedValue = new
        }
    }
}

struct JsonYamlTool: View {
    @State private var text: String
    @State private var direction: Int32
    @State private var indent: Int32 = 0

    init(_ prefill: Prefill?) {
        _text = State(initialValue: prefill?.text ?? "")
        _direction = State(initialValue: prefill?.mode ?? 0)
    }

    var body: some View {
        let toYaml = direction == 0
        let result = text.isEmpty ? nil : Result { try jsonYamlConvert(text: text, toYaml: toYaml, indent: indent == 0 ? 2 : 4) }
        Segments(title: "Direction", options: ["JSON to YAML", "YAML to JSON"], selection: $direction.carrying(result, into: $text))
        InputSection(
            toYaml ? "JSON" : "YAML", text: $text,
            prompt: toYaml ? "{\"name\": \"devkit\", \"tags\": [\"rust\"]}" : "name: devkit\ntags:\n  - rust"
        )
        Outcome(result: result) { OutputSection(title: toYaml ? "YAML result" : "JSON result", text: $0) }
        IndentSection(indent: $indent)
    }
}

private struct IndentSection: View {
    @Binding var indent: Int32

    var body: some View {
        Section { MenuRow(title: "Indentation", options: ["2 spaces", "4 spaces"], selection: $indent) }
    }
}

struct GzipTool: View {
    @State private var text: String
    @State private var mode: Int32

    init(_ prefill: Prefill?) {
        _text = State(initialValue: prefill?.text ?? "")
        _mode = State(initialValue: prefill?.mode ?? 0)
    }

    var body: some View {
        let result = text.isEmpty ? nil : Result { try gzipConvert(text: text, compress: mode == 0) }
        Segments(title: "Direction", options: ["Compress", "Decompress"], selection: $mode.carrying(result?.map(\.text), into: $text))
        InputSection(mode == 0 ? "Text" : "GZip as Base64", text: $text, prompt: mode == 0 ? "Type or paste text" : "H4sIAAAA…")
        Outcome(result: result) { gzip in
            Section {
                Stats(items: [
                    Stat(caption: "before", value: gzip.sizeBefore.formatted(.byteCount(style: .binary))),
                    Stat(caption: "after", value: gzip.sizeAfter.formatted(.byteCount(style: .binary))),
                    Stat(caption: "change", value: change(gzip), color: .accentColor),
                ])
            }
            OutputSection(title: mode == 0 ? "Compressed, as Base64" : "Decompressed text", text: gzip.text)
        }
    }

    private func change(_ r: GzipResult) -> String {
        guard r.sizeBefore > 0 else { return "0%" }
        return (Double(r.sizeAfter) / Double(r.sizeBefore) - 1)
            .formatted(.percent.precision(.fractionLength(0)).sign(strategy: .always()))
    }
}

struct FormatterTool: View {
    @State private var text: String
    @State private var language: Int32
    @State private var indent: Int32 = 0

    init(_ prefill: Prefill?) {
        _text = State(initialValue: prefill?.text ?? "")
        _language = State(initialValue: prefill?.mode ?? 0)
    }

    var body: some View {
        let result = text.isEmpty ? nil : Result { try formatCode(text: text, language: language, indent: indent == 0 ? 2 : 4) }
        Segments(title: "Language", options: ["JSON", "YAML", "XML", "SQL", "TOML"], selection: $language)
        InputSection("Source", text: $text, prompt: "Paste minified or messy code")
        Outcome(result: result) { OutputSection(title: "Formatted", text: $0) }
        IndentSection(indent: $indent)
    }
}

struct EncoderTool: View {
    @State private var text: String
    @State private var encoding: Int32 = 0
    @State private var mode: Int32

    init(_ prefill: Prefill?) {
        _text = State(initialValue: prefill?.text ?? "")
        _mode = State(initialValue: prefill?.mode ?? 0)
    }

    var body: some View {
        let result = text.isEmpty ? nil : Result { try encodeText(text: text, encoding: encoding, encode: mode == 0) }
        Segments(title: "Direction", options: ["Encode", "Decode"], selection: $mode.carrying(result, into: $text))
        Section {
            MenuRow(title: "Encoding", options: ["URL", "HTML", "Unicode", "Hex", "Binary", "ROT13"], selection: $encoding)
        }
        InputSection(mode == 0 ? "Plain text" : "Encoded text", text: $text, prompt: "Type or paste text")
        Outcome(result: result) { OutputSection(title: mode == 0 ? "Encoded" : "Decoded", text: $0) }
    }
}

struct NumberTool: View {
    @State private var text: String
    @State private var baseIndex: Int32 = 0
    @State private var widthIndex: Int32

    init(_ prefill: Prefill?) {
        _text = State(initialValue: prefill?.text ?? "0x2A")
        _widthIndex = State(initialValue: prefill == nil ? 1 : 3)
    }

    var body: some View {
        let base: UInt32 = [0, 2, 8, 10, 16][Int(baseIndex)]
        let width: UInt32 = [8, 16, 32, 64][Int(widthIndex)]
        let result = text.isEmpty ? nil : Result { try convertNumber(text: text, base: base, width: width) }
        InputSection("Number", text: $text, prompt: "255, 0xFF, 0b1010, -1", lines: 1...1)
        Section {
            MenuRow(title: "Read as", options: ["Automatic", "Binary", "Octal", "Decimal", "Hexadecimal"], selection: $baseIndex)
            MenuRow(title: "Width", options: ["8 bit", "16 bit", "32 bit", "64 bit"], selection: $widthIndex)
        }
        Outcome(result: result) { number in
            ValueRows(rows: number.rows)
            Section {
                LazyVGrid(columns: Array(repeating: GridItem(.flexible(), spacing: 6), count: 8), spacing: 8) {
                    ForEach(Array(number.bits.enumerated()), id: \.offset) { offset, on in
                        let bit = number.bits.count - 1 - offset
                        Button { text = flipBit(text: text, base: base, width: width, bit: UInt32(bit)) } label: {
                            VStack(spacing: 1) {
                                Text(on ? "1" : "0").font(.body.monospaced().weight(.semibold))
                                Text("\(bit)").font(.system(size: 9)).opacity(0.7)
                            }
                            .frame(maxWidth: .infinity, minHeight: 44)
                            .foregroundStyle(on ? AnyShapeStyle(.white) : AnyShapeStyle(.secondary))
                            .background(
                                on ? AnyShapeStyle(ToolCategory.data.color.gradient) : AnyShapeStyle(.fill.tertiary),
                                in: .rect(cornerRadius: 10, style: .continuous)
                            )
                        }
                        .buttonStyle(.plain)
                        .accessibilityLabel("Bit \(bit)")
                        .accessibilityValue(on ? "1" : "0")
                        .accessibilityIdentifier("bit-\(bit)")
                    }
                }
                .padding(.vertical, 4)
                .sensoryFeedback(.selection, trigger: number.bits)
            } header: {
                Text("Bits")
            } footer: {
                Text("Tap a bit to flip it.")
            }
        }
    }
}

struct UrlTool: View {
    @State private var text: String

    init(_ prefill: Prefill?) { _text = State(initialValue: prefill?.text ?? "") }

    var body: some View {
        InputSection("URL", text: $text, prompt: "https://example.com/path?utm_source=news&id=42", lines: 2...6, keyboard: .URL)
        if text.isEmpty {
            Hint(symbol: "link", title: "Take a link apart", text: "See the host, path and decoded parameters, and remove tracking tags before sharing.")
        }
        Outcome(result: text.isEmpty ? nil : Result { try inspectUrl(text: text) }) { url in
            if let cleaned = url.cleaned { OutputSection(title: "Without tracking parameters", text: cleaned) }
            ValueRows(title: "Parts", rows: url.parts)
            ValueRows(title: "Query parameters", rows: url.params)
            Section {
                NavigationLink(value: Route(tool: 17, prefill: Prefill(text: text))) {
                    Label("Open in HTTP Client", systemImage: "paperplane")
                }
                NavigationLink(value: Route(tool: 16, prefill: Prefill(text: url.cleaned ?? text))) {
                    Label("Make a QR code", systemImage: "qrcode")
                }
            }
        }
    }
}

/// What a tool is for, while its input is empty.
struct Hint: View {
    var symbol: String
    var title: String
    var text: String

    var body: some View {
        Section {
            ContentUnavailableView(title, systemImage: symbol, description: Text(text))
                .listRowBackground(Color.clear)
        }
    }
}
