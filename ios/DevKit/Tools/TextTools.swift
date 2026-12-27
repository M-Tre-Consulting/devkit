// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

struct TimestampTool: View {
    @State private var text: String
    @State private var zone: Int32 = 0

    init(_ prefill: Prefill?) {
        _text = State(initialValue: prefill?.text ?? String(Int(Date.now.timeIntervalSince1970)))
    }

    var body: some View {
        Section {
            HStack {
                VStack(alignment: .leading, spacing: 2) {
                    Text("Unix time now").font(.footnote).foregroundStyle(.secondary)
                    TimelineView(.periodic(from: .now, by: 1)) { context in
                        Text(String(Int(context.date.timeIntervalSince1970)))
                            .font(.title2.monospaced().weight(.semibold))
                            .contentTransition(.numericText())
                    }
                }
                Spacer()
                Button("Use now") { text = String(Int(Date.now.timeIntervalSince1970)) }
                    .buttonStyle(.bordered)
                    .buttonBorderShape(.capsule)
            }
        }
        InputSection(title: "Epoch or date", text: $text, prompt: "1700000000, 2026-01-31T12:00:00Z", lines: 1...1) {
            DatePicker("Pick a date", selection: picked)
        }
        Segments(title: "Time zone", options: ["UTC", "Local time"], selection: $zone)
        Outcome(result: text.isEmpty ? nil : Result { try convertTimestamp(text: text, local: zone == 1) }) {
            ValueRows(rows: $0)
        }
    }

    /// The date in the field, wherever it can be read.
    private var picked: Binding<Date> {
        Binding {
            let rows = try? convertTimestamp(text: text, local: false)
            let seconds = rows?.first { $0.label == "Unix seconds" }.flatMap { Double($0.value) }
            return seconds.map(Date.init(timeIntervalSince1970:)) ?? .now
        } set: {
            text = String(Int($0.timeIntervalSince1970))
        }
    }
}

struct RegexTool: View {
    @Environment(AppModel.self) private var model
    @State private var pattern = #"(\w+)@(\w+\.\w+)"#
    @State private var text: String
    @State private var ignoreCase = false
    @State private var multiLine = false
    @State private var dotAll = false

    init(_ prefill: Prefill?) {
        _text = State(initialValue: prefill?.text ?? "Write to ada@example.com or linus@kernel.org")
    }

    var body: some View {
        InputSection(title: "Pattern", text: $pattern, prompt: "[a-z]+", lines: 1...1) {
            DisclosureGroup("Options") {
                Toggle("Ignore case", isOn: $ignoreCase)
                Toggle("Multi-line", isOn: $multiLine)
                Toggle("Dot matches newline", isOn: $dotAll)
            }
        }
        InputSection("Test text", text: $text, prompt: "Text to search", lines: 2...10)
        let result = pattern.isEmpty ? nil : Result {
            try testRegex(pattern: pattern, text: text, ignoreCase: ignoreCase, multiLine: multiLine, dotMatchesNewline: dotAll)
        }
        Outcome(result: result) { found in
            if found.matches.isEmpty {
                Section { Notice(kind: .info, text: "No matches") }
            } else {
                Section("Preview") {
                    Text(highlighted(found.matches)).font(.callout.monospaced())
                }
                Section(found.total == 1 ? "1 match" : "\(found.total) matches") {
                    ForEach(Array(found.matches.enumerated()), id: \.offset) { _, match in
                        Button { model.copy(match.text) } label: {
                            VStack(alignment: .leading, spacing: 4) {
                                HStack(alignment: .firstTextBaseline) {
                                    Text(match.text.isEmpty ? "(empty match)" : match.text)
                                        .font(.callout.monospaced().weight(.semibold))
                                        .foregroundStyle(ToolCategory.text.color)
                                    Spacer()
                                    Text("\(match.start) to \(match.end)").font(.caption).foregroundStyle(.secondary)
                                }
                                ForEach(Array(match.groups.enumerated()), id: \.offset) { index, group in
                                    Text("$\(index + 1)  \(group)").font(.footnote.monospaced()).foregroundStyle(.secondary)
                                }
                            }
                            .contentShape(.rect)
                        }
                        .buttonStyle(.plain)
                        .accessibilityIdentifier("match")
                    }
                }
            }
        }
    }

    private func highlighted(_ matches: [RegexMatch]) -> AttributedString {
        var result = AttributedString()
        var position = text.startIndex
        for match in matches {
            // Offsets count UTF-8 bytes.
            let start = text.utf8.index(text.startIndex, offsetBy: Int(match.start))
            let end = text.utf8.index(text.startIndex, offsetBy: Int(match.end))
            guard start >= position, start < end else { continue }
            result += AttributedString(text[position..<start])
            var hit = AttributedString(text[start..<end])
            hit.backgroundColor = ToolCategory.text.color.opacity(0.28)
            result += hit
            position = end
        }
        return result + AttributedString(text[position...])
    }
}

struct CronTool: View {
    @State private var expression: String

    init(_ prefill: Prefill?) { _expression = State(initialValue: prefill?.text ?? "*/15 9-17 * * MON-FRI") }

    var body: some View {
        InputSection(title: "Cron expression", text: $expression, prompt: "*/15 * * * *", lines: 1...1) {
            Presets(values: ["* * * * *", "0 * * * *", "0 0 * * *", "0 9 * * MON-FRI", "0 0 1 * *", "@weekly"], selection: $expression)
        }
        Outcome(result: expression.isEmpty ? nil : Result { try explainCron(expression: expression) }) { cron in
            Section("Meaning") {
                Text(cron.description).font(.title3.weight(.medium)).accessibilityIdentifier("cron-meaning")
            }
            if !cron.nextRuns.isEmpty {
                Section("Next runs") {
                    ForEach(cron.nextRuns, id: \.self) { run in
                        // "Mon 2026-12-28 09:00  ·  in 13h 59m"
                        let parts = run.components(separatedBy: "·").map { $0.trimmingCharacters(in: .whitespaces) }
                        HStack {
                            Text(parts[0]).font(.callout.monospaced())
                            Spacer(minLength: 8)
                            if parts.count > 1 { Text(parts[1]).font(.footnote).foregroundStyle(.secondary) }
                        }
                        .accessibilityElement(children: .combine)
                    }
                }
            }
        }
        Section {} footer: { Text("Fields: minute, hour, day, month, weekday. A sixth field at the start counts seconds.") }
    }
}

struct DiffTool: View {
    @Environment(AppModel.self) private var model
    @State private var before: String
    @State private var after = ""
    @State private var ignoreSpace = false

    init(_ prefill: Prefill?) { _before = State(initialValue: prefill?.text ?? "") }

    var body: some View {
        InputSection("Before", text: $before, prompt: "Original text", lines: 3...8)
        InputSection("After", text: $after, prompt: "Changed text", lines: 3...8)
        Section {
            Toggle("Ignore trailing whitespace", isOn: $ignoreSpace)
            if before.isEmpty && after.isEmpty {
                Button("Try an example", systemImage: "sparkles") {
                    before = "server:\n  port: 8080\n  debug: true\n  workers: 2"
                    after = "server:\n  port: 8443\n  tls: true\n  workers: 2"
                }
            } else {
                Button("Swap", systemImage: "arrow.up.arrow.down") { (before, after) = (after, before) }
            }
        }
        if !(before.isEmpty && after.isEmpty) {
            let diff = compareTexts(before: before, after: after, ignoreWhitespace: ignoreSpace)
            if diff.added + diff.removed == 0 {
                Section { Notice(kind: .success, text: "The texts are identical.") }
            } else {
                Section("Changes") {
                    Stats(items: [
                        Stat(caption: "added", value: "+\(diff.added)", color: .green),
                        Stat(caption: "removed", value: "-\(diff.removed)", color: .red),
                        Stat(caption: "unchanged", value: "\(diff.unchanged)"),
                    ])
                    VStack(spacing: 0) {
                        ForEach(Array(diff.lines.enumerated()), id: \.offset) { DiffRow(line: $1) }
                    }
                    .listRowInsets(EdgeInsets())
                    if diff.hidden > 0 {
                        Text("\(diff.hidden) more lines. Copy the patch to see all of them.").font(.footnote).foregroundStyle(.secondary)
                    }
                    HStack {
                        Button("Copy patch", systemImage: "doc.on.doc") { model.copy(diff.patch) }
                        Spacer()
                        ShareLink(item: diff.patch)
                    }
                    .buttonStyle(.borderless)
                }
            }
        }
    }
}

private struct DiffRow: View {
    var line: DiffLine

    var body: some View {
        let (sign, color): (String, Color) = switch line.kind {
        case .same: (" ", .clear)
        case .added: ("+", .green)
        case .removed: ("-", .red)
        }
        HStack(alignment: .firstTextBaseline, spacing: 8) {
            Text("\(line.number)").foregroundStyle(.tertiary).frame(minWidth: 26, alignment: .trailing)
            Text(sign).foregroundStyle(color).bold()
            Text(line.text).frame(maxWidth: .infinity, alignment: .leading)
        }
        .font(.footnote.monospaced())
        .padding(.vertical, 4)
        .padding(.trailing, 12)
        .background(color.opacity(0.14))
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("\(line.kind == .added ? "Added" : line.kind == .removed ? "Removed" : ""), \(line.text)")
    }
}

struct TextTool: View {
    @State private var text: String
    @State private var view: Int32 = 0
    @State private var previous: [String] = []

    init(_ prefill: Prefill?) { _text = State(initialValue: prefill?.text ?? "parse HTTP response") }

    var body: some View {
        InputSection(title: "Text", text: $text, prompt: "Type or paste text", lines: 2...10) {
            let count = countText(text: text)
            Stats(items: [
                Stat(caption: "characters", value: count.characters.formatted()),
                Stat(caption: "words", value: count.words.formatted()),
                Stat(caption: "lines", value: count.lines.formatted()),
                Stat(caption: "bytes", value: count.bytes.formatted()),
            ])
        }
        Segments(title: "Operation", options: ["Change case", "Edit lines"], selection: $view)
        if view == 0 {
            if !text.isEmpty { ValueRows(rows: textCases(text: text)) }
        } else {
            Section {
                ForEach(Array(Self.operations.enumerated()), id: \.offset) { index, operation in
                    Button(operation.0, systemImage: operation.1) {
                        previous.append(text)
                        text = editLines(text: text, operation: Int32(index))
                    }
                    .disabled(text.isEmpty)
                }
            }
            Section {
                Button("Undo", systemImage: "arrow.uturn.backward") { text = previous.removeLast() }.disabled(previous.isEmpty)
            }
        }
    }

    private static let operations = [
        ("Sort A to Z", "arrow.down"), ("Sort Z to A", "arrow.up"), ("Remove duplicates", "square.on.square.dashed"),
        ("Reverse order", "arrow.up.arrow.down"), ("Trim spaces", "scissors"),
        ("Remove empty lines", "line.3.horizontal.decrease"), ("Join into one line", "arrow.right.to.line"),
    ]
}
