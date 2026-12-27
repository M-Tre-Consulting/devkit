// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

import AppIntents

// Shortcuts and Siri.

struct OpenToolIntent: AppIntent {
    static let title: LocalizedStringResource = "Open Tool"
    static let description = IntentDescription("Opens one of the DevKit tools, with text to start from if you like.")
    static let openAppWhenRun = true

    @Parameter(title: "Tool") var tool: ToolEntity
    @Parameter(title: "Text") var text: String?

    @MainActor func perform() async throws -> some IntentResult {
        AppModel.shared.open(Route(tool: Int32(tool.id), prefill: text.map { Prefill(text: $0) }))
        return .result()
    }
}

struct ToolEntity: AppEntity {
    static let typeDisplayRepresentation: TypeDisplayRepresentation = "Tool"
    static let defaultQuery = ToolQuery()

    var id: Int
    var title: String
    var symbol: String
    var displayRepresentation: DisplayRepresentation {
        DisplayRepresentation(title: "\(title)", image: .init(systemName: symbol))
    }

    init(_ tool: Tool) { (id, title, symbol) = (Int(tool.id), tool.title, tool.symbol) }
}

struct ToolQuery: EntityStringQuery {
    func entities(for ids: [Int]) async throws -> [ToolEntity] {
        allTools().filter { ids.contains(Int($0.id)) }.map(ToolEntity.init)
    }
    func entities(matching text: String) async throws -> [ToolEntity] { searchTools(query: text).map(ToolEntity.init) }
    func suggestedEntities() async throws -> [ToolEntity] { allTools().map(ToolEntity.init) }
}

struct GeneratePasswordIntent: AppIntent {
    static let title: LocalizedStringResource = "Generate Password"
    static let description = IntentDescription("Makes a random password on this iPhone.")

    @Parameter(title: "Characters", default: 20, inclusiveRange: (8, 64)) var length: Int
    @Parameter(title: "Symbols", default: true) var symbols: Bool

    func perform() async throws -> some IntentResult & ReturnsValue<String> {
        let request = SecretRequest(kind: 0, length: UInt32(length), upper: true, digits: true, symbols: symbols, avoidAmbiguous: true)
        return .result(value: try generateSecret(request: request).value)
    }
}

struct GenerateUuidIntent: AppIntent {
    static let title: LocalizedStringResource = "Generate UUID"
    static let description = IntentDescription("Makes a random UUID, version 4.")

    func perform() async throws -> some IntentResult & ReturnsValue<String> {
        .result(value: try generateUuids(version: 1, count: 1, uppercase: false, hyphens: true)[0])
    }
}

struct DevKitShortcuts: AppShortcutsProvider {
    static var appShortcuts: [AppShortcut] {
        AppShortcut(intent: OpenToolIntent(), phrases: ["Open a tool in \(.applicationName)"], shortTitle: "Open Tool", systemImageName: "wrench.and.screwdriver")
        AppShortcut(intent: GeneratePasswordIntent(), phrases: ["Generate a password with \(.applicationName)"], shortTitle: "Generate Password", systemImageName: "ellipsis.rectangle")
        AppShortcut(intent: GenerateUuidIntent(), phrases: ["Generate a UUID with \(.applicationName)"], shortTitle: "Generate UUID", systemImageName: "tag")
    }
}
