// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

/// Finds tools by name, and recognizes data typed or pasted into the field.
struct SearchView: View {
    @State private var query = ""

    var body: some View {
        let words = query.trimmingCharacters(in: .whitespacesAndNewlines)
        // Only confident matches, so ordinary searches stay uncluttered.
        let suggestions = words.count >= 4 ? detect(text: words).filter { $0.score >= 70 } : []
        let tools = searchTools(query: words)
        NavigationStack {
            results(suggestions, tools, words)
                .navigationTitle("Search")
                // In the bar: left to the tab bar, the field does not show up on iOS 27.
                .searchable(
                    text: $query, placement: .navigationBarDrawer(displayMode: .always),
                    prompt: "Tools, or paste a token, a link…"
                )
                .autocorrectionDisabled()
                .textInputAutocapitalization(.never)
                .toolDestinations()
        }
    }

    private func results(_ suggestions: [Suggestion], _ tools: [Tool], _ words: String) -> some View {
        List {
            Group {
                if !suggestions.isEmpty {
                    Section("Recognized") {
                        ForEach(suggestions, id: \.tool.id) { SuggestionRow(suggestion: $0) }
                    }
                }
                if !tools.isEmpty {
                    Section(words.isEmpty ? "All tools" : "Tools") {
                        ForEach(tools) { ToolRow(tool: $0) }
                    }
                }
            }
            .listRowBackground(Color(.cell))
        }
        .canvas()
        .overlay {
            if suggestions.isEmpty, tools.isEmpty { ContentUnavailableView.search(text: words) }
        }
    }
}
