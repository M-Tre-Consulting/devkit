// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

struct WelcomeView: View {
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        ScrollView {
            VStack(spacing: 36) {
                VStack(spacing: 18) {
                    AppGlyph(size: 84)
                    Text("Welcome to DevKit").font(.largeTitle.bold()).multilineTextAlignment(.center)
                }
                VStack(alignment: .leading, spacing: 26) {
                    point("clipboard.fill", "Paste anything", "Smart Paste recognizes tokens, links, JSON, colors and more, then opens the right tool.")
                    point("wrench.and.screwdriver.fill", "26 tools, instant results", "Most tools update as you type. Tap any value to copy it.")
                    point("hand.raised.fill", "Private by design", "No accounts or tracking. Your text stays on this iPhone unless you send it.")
                }
            }
            .padding(.horizontal, 30)
            .padding(.top, 56)
        }
        .scrollBounceBehavior(.basedOnSize)
        .safeAreaInset(edge: .bottom) {
            Button { dismiss() } label: {
                Text("Get Started").font(.headline).frame(maxWidth: .infinity).padding(.vertical, 6)
            }
            .buttonStyle(.glassProminent)
            .tint(Color.action)
            .padding(.horizontal, 30)
            .padding(.bottom, 16)
            .accessibilityIdentifier("get-started")
        }
    }

    private func point(_ symbol: String, _ title: String, _ text: String) -> some View {
        HStack(spacing: 18) {
            Image(systemName: symbol).font(.title).foregroundStyle(.tint).frame(width: 42)
            VStack(alignment: .leading, spacing: 2) {
                Text(title).font(.headline)
                Text(text).font(.subheadline).foregroundStyle(.secondary)
            }
        }
        .accessibilityElement(children: .combine)
    }
}
