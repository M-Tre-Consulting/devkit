// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

struct HomeView: View {
    @Environment(AppModel.self) private var model
    @State private var pasted: [Suggestion] = []
    @State private var nothingFound = false
    @State private var editingFavorites = false

    var body: some View {
        List {
            smartPaste
            shelf
            ForEach(ToolCategory.allCases) { category in
                Section(category.title) {
                    ForEach(model.tools.filter { $0.kind == category }) { ToolRow(tool: $0) }
                }
                .listRowBackground(Color(.cell))
            }
        }
        .canvas()
        .navigationTitle("DevKit")
        .sheet(isPresented: $editingFavorites) { FavoritesEditor() }
        .animation(.snappy, value: pasted)
        .animation(.snappy, value: nothingFound)
    }

    // Reading the clipboard through the system's own button needs no permission prompt.
    private var smartPaste: some View {
        Section {
            HStack(spacing: 14) {
                VStack(alignment: .leading, spacing: 4) {
                    Label("Smart Paste", systemImage: "sparkles").font(.title3.weight(.bold))
                    Text("Copy anything. DevKit finds the tool for it.").font(.subheadline).opacity(0.85)
                }
                .foregroundStyle(.white)
                Spacer(minLength: 0)
                PasteButton(payloadType: String.self) { items in
                    let found = confident(detect(text: items.first ?? ""))
                    Task { @MainActor in
                        pasted = found
                        nothingFound = found.isEmpty
                    }
                }
                .buttonBorderShape(.capsule)
                .tint(Color(rgb: 0x123F35))
            }
            .padding(.vertical, 12)
            .listRowBackground(
                LinearGradient(colors: [Color(rgb: 0x2F8F76), Color(rgb: 0x1C5A4B)], startPoint: .topLeading, endPoint: .bottomTrailing)
            )
            Group {
                ForEach(pasted, id: \.tool.id) { SuggestionRow(suggestion: $0) }
                if !pasted.isEmpty { Button("Clear") { pasted = [] } }
            }
            .listRowBackground(Color(.cell))
            if nothingFound {
                Text("Nothing recognized. Pick a tool below and paste it there.")
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
                    .listRowBackground(Color(.cell))
            }
        }
    }

    /// Anything can be hashed or turned into a QR code. That is only worth saying when nothing
    /// better was recognized.
    private nonisolated func confident(_ found: [Suggestion]) -> [Suggestion] {
        (found.first?.score ?? 0) >= 70 ? found.filter { $0.score >= 40 } : found
    }

    /// Favorites, then what was opened last, then a few tools to start from.
    private var shelfTools: [Tool] {
        var ids: [Int32] = []
        for id in model.favorites + model.recents + [17, 21, 14, 16, 10, 2] where !ids.contains(id) { ids.append(id) }
        return ids.prefix(max(8, model.favorites.count)).compactMap(model.tool)
    }

    private var shelf: some View {
        Section {
            ScrollView(.horizontal) {
                HStack(spacing: 12) {
                    ForEach(shelfTools) { tool in
                        let isFavorite = model.favorites.contains(tool.id)
                        Button { model.path.append(Route(tool: tool.id)) } label: { ToolCard(tool: tool, isFavorite: isFavorite) }
                            .buttonStyle(.plain)
                            .contextMenu { FavoriteButton(tool: tool.id) }
                            .accessibilityLabel(isFavorite ? "\(tool.title), favorite" : tool.title)
                            .accessibilityIdentifier("\(isFavorite ? "favorite" : "card")-\(tool.id)")
                    }
                }
                .scrollTargetLayout()
            }
            .scrollTargetBehavior(.viewAligned)
            .contentMargins(.trailing, 28, for: .scrollContent)
            .scrollIndicators(.hidden)
            .clipShape(.rect(cornerRadius: 24, style: .continuous))
            .mask {
                // The row ends before the screen does: let the last card fade instead of cutting it.
                HStack(spacing: 0) {
                    Rectangle()
                    LinearGradient(colors: [.black, .clear], startPoint: .leading, endPoint: .trailing).frame(width: 28)
                }
            }
            .listRowInsets(EdgeInsets())
            .listRowBackground(Color.clear)
        } header: {
            HStack {
                Text("Quick access")
                Spacer()
                Menu("Quick access options", systemImage: "ellipsis") {
                    Button("Edit Favorites", systemImage: "star") { editingFavorites = true }
                    Button("Clear Recents", systemImage: "clock.arrow.circlepath") { withAnimation { model.clearHistory() } }
                        .disabled(model.recents.isEmpty)
                }
                .labelStyle(.iconOnly)
                .accessibilityIdentifier("shelf-menu")
            }
        }
    }
}

private struct ToolCard: View {
    var tool: Tool
    var isFavorite: Bool

    var body: some View {
        VStack(alignment: .leading, spacing: 0) {
            HStack(alignment: .top) {
                Image(systemName: tool.symbol).font(.title2.weight(.semibold))
                Spacer()
                if isFavorite { Image(systemName: "star.fill").font(.caption) }
            }
            Spacer(minLength: 12)
            Text(tool.title)
                .font(.subheadline.weight(.semibold))
                .multilineTextAlignment(.leading)
                .lineLimit(2)
                .minimumScaleFactor(0.8)
        }
        .foregroundStyle(.white)
        .padding(14)
        .frame(width: 132, height: 112, alignment: .leading)
        .background(tool.kind.color.gradient, in: .rect(cornerRadius: 24, style: .continuous))
        .contentShape(.contextMenuPreview, .rect(cornerRadius: 24, style: .continuous))
    }
}

struct ToolRow: View {
    @Environment(AppModel.self) private var model
    var tool: Tool

    var body: some View {
        NavigationLink(value: Route(tool: tool.id)) {
            HStack(spacing: 14) {
                ToolIcon(tool: tool)
                VStack(alignment: .leading, spacing: 1) {
                    Text(tool.title)
                    Text(tool.summary).font(.footnote).foregroundStyle(.secondary)
                }
            }
        }
        .accessibilityIdentifier("tool-\(tool.id)")
        .swipeActions(edge: .leading) { FavoriteButton(tool: tool.id).tint(.yellow) }
        .contextMenu { FavoriteButton(tool: tool.id) }
    }
}

struct SuggestionRow: View {
    var suggestion: Suggestion

    var body: some View {
        NavigationLink(value: Route(tool: suggestion.tool.id, prefill: Prefill(text: suggestion.payload, mode: suggestion.mode))) {
            HStack(spacing: 14) {
                ToolIcon(tool: suggestion.tool)
                VStack(alignment: .leading, spacing: 1) {
                    Text(suggestion.kind).font(.footnote).foregroundStyle(.secondary)
                    Text("Open in \(suggestion.tool.title)")
                }
            }
        }
        .accessibilityIdentifier("suggestion-\(suggestion.tool.id)")
    }
}

struct FavoriteButton: View {
    @Environment(AppModel.self) private var model
    var tool: Int32

    var body: some View {
        let isFavorite = model.favorites.contains(tool)
        Button(isFavorite ? "Remove from Favorites" : "Add to Favorites", systemImage: isFavorite ? "star.slash" : "star") {
            withAnimation { model.toggleFavorite(tool) }
        }
    }
}

private struct FavoritesEditor: View {
    @Environment(AppModel.self) private var model
    @Environment(\.dismiss) private var dismiss

    var body: some View {
        @Bindable var model = model
        NavigationStack {
            List {
                Section {
                    ForEach(model.favorites.compactMap(model.tool)) { tool in
                        HStack(spacing: 14) {
                            ToolIcon(tool: tool)
                            Text(tool.title)
                        }
                    }
                    .onMove { model.favorites.move(fromOffsets: $0, toOffset: $1) }
                    .onDelete { model.favorites.remove(atOffsets: $0) }
                }
                Section("Add") {
                    ForEach(model.tools.filter { !model.favorites.contains($0.id) }) { tool in
                        Button { withAnimation { model.toggleFavorite(tool.id) } } label: {
                            HStack(spacing: 14) {
                                Image(systemName: "plus.circle.fill").foregroundStyle(.green).font(.title3)
                                ToolIcon(tool: tool)
                                Text(tool.title).foregroundStyle(Color.primary)
                            }
                        }
                    }
                }
            }
            .canvas()
            .environment(\.editMode, .constant(.active))
            .navigationTitle("Favorites")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                ToolbarItem(placement: .confirmationAction) {
                    Button("Done", systemImage: "checkmark", role: .confirm) { dismiss() }
                }
            }
        }
    }
}
