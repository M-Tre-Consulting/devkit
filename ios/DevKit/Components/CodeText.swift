// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

/// A text box for code. SwiftUI's own cannot turn off smart quotes and dashes, which would
/// corrupt JSON, patterns and commands while they are typed.
struct CodeText: UIViewRepresentable {
    @Binding var text: String
    var prompt = ""
    /// One line that submits with return, or a box that grows and then scrolls.
    var lines = 1...1
    var keyboard = UIKeyboardType.default
    var submitLabel = UIReturnKeyType.done
    var onSubmit: () -> Void = {}

    private static let margin: CGFloat = 8
    private var singleLine: Bool { lines.upperBound == 1 }

    func makeCoordinator() -> Coordinator { Coordinator(self) }

    func makeUIView(context: Context) -> UITextView {
        let view = UITextView()
        let coordinator = context.coordinator
        view.delegate = coordinator
        view.backgroundColor = .clear
        // Part of the view, so a tap just above or below the text counts too.
        view.textContainerInset = UIEdgeInsets(top: Self.margin, left: 0, bottom: Self.margin, right: 0)
        view.textContainer.lineFragmentPadding = 0
        view.font = UIFontMetrics(forTextStyle: .body).scaledFont(for: .monospacedSystemFont(ofSize: 16, weight: .regular))
        view.adjustsFontForContentSizeCategory = true
        view.autocorrectionType = .no
        view.autocapitalizationType = .none
        view.spellCheckingType = .no
        view.smartQuotesType = .no
        view.smartDashesType = .no
        view.smartInsertDeleteType = .no
        view.inlinePredictionType = .no
        view.writingToolsBehavior = .none
        view.dataDetectorTypes = []
        view.keyboardType = keyboard
        view.returnKeyType = singleLine ? submitLabel : .default
        view.alwaysBounceVertical = false
        view.inputAccessoryView = keyboard == .default ? coordinator.symbolBar(for: view) : nil
        view.setContentCompressionResistancePriority(.defaultLow, for: .horizontal)

        let label = coordinator.placeholder
        label.font = view.font
        label.adjustsFontForContentSizeCategory = true
        label.textColor = .placeholderText
        label.numberOfLines = singleLine ? 1 : 0
        label.isAccessibilityElement = false
        label.translatesAutoresizingMaskIntoConstraints = false
        view.addSubview(label)
        NSLayoutConstraint.activate([
            label.topAnchor.constraint(equalTo: view.contentLayoutGuide.topAnchor, constant: Self.margin),
            label.leadingAnchor.constraint(equalTo: view.frameLayoutGuide.leadingAnchor),
            label.widthAnchor.constraint(lessThanOrEqualTo: view.frameLayoutGuide.widthAnchor),
        ])
        return view
    }

    func updateUIView(_ view: UITextView, context: Context) {
        context.coordinator.parent = self
        if view.text != text {
            view.text = text
        }
        view.accessibilityLabel = prompt
        context.coordinator.placeholder.text = prompt
        context.coordinator.placeholder.isHidden = !text.isEmpty
    }

    func sizeThatFits(_ proposal: ProposedViewSize, uiView view: UITextView, context: Context) -> CGSize? {
        guard let width = proposal.width, width > 0, width.isFinite, let line = view.font?.lineHeight else { return nil }
        let content = view.sizeThatFits(CGSize(width: width, height: .greatestFiniteMagnitude)).height
        // A long address wraps over a few lines instead of hiding its end.
        let most = singleLine ? 5 : lines.upperBound
        let margins = 2 * Self.margin
        let height = min(max(content, line * CGFloat(lines.lowerBound) + margins), line * CGFloat(most) + margins)
        return CGSize(width: width, height: height.rounded(.up))
    }

    @MainActor
    final class Coordinator: NSObject, UITextViewDelegate {
        var parent: CodeText
        let placeholder = UILabel()

        init(_ parent: CodeText) { self.parent = parent }

        func textViewDidChange(_ view: UITextView) {
            placeholder.isHidden = !view.text.isEmpty
            parent.text = view.text
        }

        func textView(_ view: UITextView, shouldChangeTextIn range: NSRange, replacementText new: String) -> Bool {
            guard parent.singleLine, new.contains(where: \.isNewline) else { return true }
            if new == "\n" {
                view.resignFirstResponder()
                parent.onSubmit()
            } else if let place = Range(range, in: view.text) {
                // Pasted text often ends with a line break.
                let flat = new.split(whereSeparator: \.isNewline).joined(separator: " ")
                view.text.replaceSubrange(place, with: flat)
                textViewDidChange(view)
            }
            return false
        }

        /// The symbols code needs most sit two keyboards away on an iPhone.
        func symbolBar(for view: UITextView) -> UIView {
            let bar = UIToolbar(frame: CGRect(x: 0, y: 0, width: 320, height: 44))
            let symbols = ["{", "}", "[", "]", "\"", ":", "/", "\\"].map { symbol in
                let item = UIBarButtonItem(title: symbol, primaryAction: UIAction(title: symbol) { [weak view] _ in
                    view?.insertText(symbol)
                })
                item.setTitleTextAttributes([.font: UIFont.monospacedSystemFont(ofSize: 17, weight: .medium)], for: .normal)
                return item
            }
            let done = UIBarButtonItem(systemItem: .done, primaryAction: UIAction { [weak view] _ in
                view?.resignFirstResponder()
            })
            bar.items = symbols + [.flexibleSpace(), done]
            bar.sizeToFit()
            return bar
        }
    }
}
