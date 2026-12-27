// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

// The pieces tool screens are made of.

import SwiftUI

struct ToolIcon: View {
    var tool: Tool
    var size: CGFloat = 34

    var body: some View {
        Image(systemName: tool.symbol)
            .font(.system(size: size * 0.48, weight: .semibold))
            .foregroundStyle(.white)
            .frame(width: size, height: size)
            .background(tool.kind.color.gradient, in: .rect(cornerRadius: size * 0.27, style: .continuous))
            .accessibilityHidden(true)
    }
}

/// The system paste control, which reads the clipboard without a permission prompt, in softer
/// colors than SwiftUI's `PasteButton` allows: there is one on every field.
struct PasteIcon: UIViewRepresentable {
    var action: (String) -> Void

    func makeUIView(context: Context) -> Target {
        let configuration = UIPasteControl.Configuration()
        configuration.displayMode = .iconOnly
        configuration.cornerStyle = .capsule
        configuration.baseBackgroundColor = UIColor(resource: .pasteBackground)
        configuration.baseForegroundColor = UIColor(resource: .pasteForeground)
        return Target(control: UIPasteControl(configuration: configuration))
    }

    func updateUIView(_ view: Target, context: Context) { view.action = action }

    func sizeThatFits(_ proposal: ProposedViewSize, uiView: Target, context: Context) -> CGSize? {
        // Smaller than its own size, the control turns into an empty box that does nothing. It
        // does not always know that size yet, hence the minimum.
        let own = uiView.control.intrinsicContentSize
        return CGSize(width: max(own.width, 44), height: max(own.height, 38))
    }

    final class Target: UIView {
        var action: (String) -> Void = { _ in }
        let control: UIPasteControl

        init(control: UIPasteControl) {
            self.control = control
            super.init(frame: CGRect(x: 0, y: 0, width: 44, height: 38))
            pasteConfiguration = UIPasteConfiguration(forAccepting: NSString.self)
            control.target = self
            addSubview(control)
        }

        override func layoutSubviews() {
            super.layoutSubviews()
            control.frame = bounds
        }

        @available(*, unavailable)
        required init?(coder: NSCoder) { fatalError() }

        override func paste(itemProviders: [NSItemProvider]) {
            guard let item = itemProviders.first(where: { $0.canLoadObject(ofClass: String.self) }) else { return }
            _ = item.loadObject(ofClass: String.self) { [weak self] text, _ in
                guard let text else { return }
                Task { @MainActor in self?.action(text) }
            }
        }
    }
}

extension View {
    /// The faint brand green behind lists.
    func canvas() -> some View {
        scrollContentBackground(.hidden).background(Color(.launchBackground), ignoresSafeAreaEdges: .all)
    }
}

/// Alternatives that fit side by side.
struct Segments: View {
    var title: String
    var options: [String]
    @Binding var selection: Int32

    var body: some View {
        Section {
            Picker(title, selection: $selection) {
                ForEach(Array(options.enumerated()), id: \.offset) { Text($1).tag(Int32($0)) }
            }
            .pickerStyle(.segmented)
            .listRowInsets(EdgeInsets())
            .listRowBackground(Color.clear)
        }
    }
}

/// Alternatives that do not: a row with a menu.
struct MenuRow: View {
    var title: String
    var options: [String]
    @Binding var selection: Int32

    var body: some View {
        Picker(title, selection: $selection) {
            ForEach(Array(options.enumerated()), id: \.offset) { Text($1).tag(Int32($0)) }
        }
    }
}

/// Examples to fill a field with one tap.
struct Presets: View {
    var values: [String]
    @Binding var selection: String

    var body: some View {
        ScrollView(.horizontal) {
            HStack(spacing: 8) {
                ForEach(values, id: \.self) { value in
                    Button(value) { selection = value }
                        .font(.footnote.monospaced())
                        .buttonStyle(.bordered)
                        .buttonBorderShape(.capsule)
                        .tint(value == selection ? Color.accentColor : .secondary)
                        .accessibilityAddTraits(value == selection ? .isSelected : [])
                }
            }
            .padding(.horizontal, 20)
        }
        .scrollIndicators(.hidden)
        .listRowInsets(EdgeInsets(top: 8, leading: 0, bottom: 8, trailing: 0))
    }
}

/// Input: a titled box with paste and clear.
struct InputSection<Extra: View>: View {
    var title: String
    @Binding var text: String
    var prompt = ""
    var lines = 4...12
    var keyboard = UIKeyboardType.default
    var submitLabel = UIReturnKeyType.done
    var onSubmit: () -> Void = {}
    @ViewBuilder var extra: Extra

    var body: some View {
        Section(title) {
            let layout = lines.upperBound == 1 ? AnyLayout(HStackLayout(spacing: 10)) : AnyLayout(VStackLayout(spacing: 8))
            layout {
                CodeText(
                    text: $text, prompt: prompt, lines: lines, keyboard: keyboard,
                    submitLabel: submitLabel, onSubmit: onSubmit
                )
                .accessibilityIdentifier("input-\(title)")
                .padding(.vertical, -4)
                HStack(spacing: 14) {
                    if lines.upperBound > 1 { Spacer() }
                    if !text.isEmpty {
                        Button("Clear", systemImage: "xmark.circle.fill") { text = "" }
                            .labelStyle(.iconOnly)
                            .buttonStyle(.borderless)
                            .foregroundStyle(.tertiary)
                            .accessibilityIdentifier("clear-\(title)")
                    }
                    PasteIcon { pasted in
                        text = lines.upperBound == 1 ? pasted.trimmingCharacters(in: .whitespacesAndNewlines) : pasted
                    }
                }
            }
            extra
        }
    }
}

extension InputSection where Extra == EmptyView {
    init(
        _ title: String, text: Binding<String>, prompt: String = "", lines: ClosedRange<Int> = 4...12,
        keyboard: UIKeyboardType = .default, submitLabel: UIReturnKeyType = .done, onSubmit: @escaping () -> Void = {}
    ) {
        self.init(
            title: title, text: text, prompt: prompt, lines: lines, keyboard: keyboard,
            submitLabel: submitLabel, onSubmit: onSubmit
        ) { EmptyView() }
    }
}

/// Output: selectable text, with copy and share.
struct OutputSection: View {
    @Environment(AppModel.self) private var model
    var title: String
    var text: String
    @State private var expanded = false

    /// Laying out megabytes of text would freeze the screen. Copy and share always use all of it.
    private static let limit = 20_000

    var body: some View {
        if !text.isEmpty {
            Section {
                VStack(alignment: .leading, spacing: 10) {
                    Text(text.prefix(Self.limit))
                        .font(.callout.monospaced())
                        .textSelection(.enabled)
                        .lineLimit(expanded ? nil : 14)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .accessibilityIdentifier("output-\(title)")
                    if text.utf8.count > Self.limit, expanded {
                        Text("Only the beginning is shown. Copy or share to get everything.")
                            .font(.footnote)
                            .foregroundStyle(.secondary)
                    }
                }
                if isLong {
                    Button(expanded ? "Show less" : "Show all") { withAnimation { expanded.toggle() } }
                }
                HStack {
                    Button("Copy", systemImage: "doc.on.doc") { model.copy(text) }
                        .accessibilityIdentifier("copy-\(title)")
                    Spacer()
                    ShareLink(item: text) { Label("Share", systemImage: "square.and.arrow.up") }
                }
                .buttonStyle(.borderless)
            } header: {
                Text(title)
            }
        }
    }

    private var isLong: Bool {
        text.utf8.count > 700 || text.utf8.lazy.filter { $0 == UInt8(ascii: "\n") }.prefix(14).count == 14
    }
}

/// A labelled value. Tapping copies it.
struct ValueRow: View {
    @Environment(AppModel.self) private var model
    var label: String
    var value: String

    var body: some View {
        Button { model.copy(value) } label: {
            HStack(spacing: 12) {
                VStack(alignment: .leading, spacing: 3) {
                    Text(label).font(.footnote).foregroundStyle(.secondary)
                    Text(value).font(.callout.monospaced()).foregroundStyle(.primary)
                }
                .multilineTextAlignment(.leading)
                Spacer(minLength: 0)
                Image(systemName: "doc.on.doc").font(.footnote).foregroundStyle(.tertiary)
            }
            .contentShape(.rect)
        }
        .buttonStyle(.plain)
        .contextMenu {
            Button("Copy", systemImage: "doc.on.doc") { model.copy(value) }
            ShareLink(item: value)
        }
        .accessibilityElement(children: .ignore)
        .accessibilityLabel("\(label), \(value)")
        .accessibilityHint("Copies the value")
        .accessibilityAddTraits(.isButton)
        .accessibilityIdentifier("value-\(label)")
    }
}

struct ValueRows: View {
    var title: String?
    var rows: [Row]

    var body: some View {
        if !rows.isEmpty {
            Section {
                ForEach(Array(rows.enumerated()), id: \.offset) { ValueRow(label: $1.label, value: $1.value) }
            } header: {
                if let title { Text(title) }
            }
        }
    }
}

/// A message about the input or the result.
struct Notice: View {
    enum Kind { case error, warning, success, info }
    var kind = Kind.error
    var text: String

    var body: some View {
        Label {
            Text(text).font(.callout)
        } icon: {
            Image(systemName: symbol).foregroundStyle(color)
        }
        .listRowBackground(color.opacity(0.13))
        .accessibilityIdentifier(kind == .error ? "error" : "notice")
    }

    private var symbol: String {
        switch kind {
        case .error: "exclamationmark.triangle.fill"
        case .warning: "exclamationmark.circle.fill"
        case .success: "checkmark.circle.fill"
        case .info: "info.circle.fill"
        }
    }

    private var color: Color {
        switch kind {
        case .error: .red
        case .warning: .orange
        case .success: .green
        case .info: .blue
        }
    }
}

/// The outcome of an engine that runs while typing: the result, or what is wrong with the input.
struct Outcome<Value, Content: View>: View {
    var result: Result<Value, Error>?
    @ViewBuilder var content: (Value) -> Content

    var body: some View {
        switch result {
        case .success(let value): content(value)
        case .failure(let error): Section { Notice(text: error.reason) }
        case nil: EmptyView()
        }
    }
}

struct Stat: Identifiable {
    var caption: String
    var value: String
    var color = Color.primary
    var id: String { caption }
}

struct Stats: View {
    var items: [Stat]

    var body: some View {
        HStack(spacing: 0) {
            ForEach(items) { item in
                VStack(spacing: 2) {
                    Text(item.value)
                        .font(.title3.weight(.semibold).monospacedDigit())
                        .foregroundStyle(item.color)
                        .lineLimit(1)
                        .minimumScaleFactor(0.6)
                        .contentTransition(.numericText())
                    Text(item.caption).font(.caption).foregroundStyle(.secondary).lineLimit(1).minimumScaleFactor(0.7)
                }
                .frame(maxWidth: .infinity)
                .accessibilityElement(children: .combine)
            }
        }
        .padding(.vertical, 4)
    }
}

/// The main action of a screen that waits for something.
struct RunButton: View {
    var title: String
    var symbol: String
    var running = false
    var enabled = true
    var stop: () -> Void = {}
    var action: () -> Void

    var body: some View {
        Section {
            Button {
                UIApplication.shared.sendAction(#selector(UIResponder.resignFirstResponder), to: nil, from: nil, for: nil)
                if running { stop() } else { action() }
            } label: {
                HStack(spacing: 10) {
                    if running { ProgressView().tint(.white) } else { Image(systemName: symbol) }
                    Text(running ? "Stop" : title)
                }
                .font(.headline)
                .frame(maxWidth: .infinity)
                .padding(.vertical, 6)
            }
            .buttonStyle(.glassProminent)
            .tint(Color.action)
            .disabled(!enabled && !running)
            .listRowInsets(EdgeInsets())
            .listRowBackground(Color.clear)
            .accessibilityIdentifier("run")
        }
    }
}

extension Color {
    /// The accent behind white text, dark enough for it in both themes.
    static let action = Color(rgb: 0x2C7A66)
}

struct Badge: View {
    var text: String
    var color = Color.secondary

    var body: some View {
        Text(text)
            .font(.caption.weight(.semibold))
            .padding(.horizontal, 8)
            .padding(.vertical, 3)
            .foregroundStyle(color)
            .background(color.opacity(0.15), in: .capsule)
            .lineLimit(1)
    }
}
