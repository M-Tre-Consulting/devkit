// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

/// Text a tool opens with, from Smart Paste or from another tool.
struct Prefill: Hashable {
    var text: String
    var mode: Int32 = 0
}

struct Route: Hashable {
    var tool: Int32
    var prefill: Prefill?
}

enum AppTab: Hashable {
    case tools, settings, search
}

/// What the whole app shares. Favorites, recents and settings are stored by the Rust core.
@MainActor @Observable
final class AppModel {
    static let shared = AppModel()

    let tools: [Tool]
    var tab = AppTab.tools
    var path: [Route] = []
    private(set) var recents: [Int32]
    var favorites: [Int32] {
        didSet { if favorites != oldValue { saveFavorites(ids: favorites) } }
    }
    var preferences: Preferences {
        didSet { if preferences != oldValue { savePreferences(p: preferences) } }
    }

    /// Counts copies: each change shows the confirmation again.
    private(set) var copies = 0

    private init() {
        // Never fails on iOS, and without the folder the app still works, it just forgets.
        let folder = URL.applicationSupportDirectory.appending(path: "DevKit")
        try? FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
        setStorageFolder(path: folder.path(percentEncoded: false))

        tools = allTools()
        favorites = loadFavorites()
        recents = loadRecents()
        preferences = loadPreferences()

        #if DEBUG
        // For the UI tests: open one tool, or start from a clean app.
        let arguments = UserDefaults.standard
        if arguments.bool(forKey: "CleanStart") {
            favorites = []
            clearHistory()
            preferences = Preferences(theme: 0, hashAlgorithm: 2, uuidVersion: 1, timestampFormat: 0, welcomeSeen: true)
        }
        if arguments.integer(forKey: "StartTool") > 0 {
            path = [Route(tool: Int32(arguments.integer(forKey: "StartTool")))]
        }
        #endif
    }

    var colorScheme: ColorScheme? {
        [1: .light, 2: .dark][preferences.theme]
    }

    func tool(_ id: Int32) -> Tool? {
        tools.first { $0.id == id }
    }

    func open(_ route: Route) {
        tab = .tools
        path = [route]
    }

    func open(_ item: UIApplicationShortcutItem) {
        guard let id = item.userInfo?["id"] as? NSNumber else { return }
        open(Route(tool: id.int32Value))
    }

    func opened(_ id: Int32) {
        recents = recordOpened(tool: id)
    }

    func clearHistory() {
        clearRecents()
        recents = []
    }

    func toggleFavorite(_ id: Int32) {
        if let index = favorites.firstIndex(of: id) {
            favorites.remove(at: index)
        } else {
            favorites.append(id)
        }
    }

    func copy(_ text: String) {
        UIPasteboard.general.string = text
        copies += 1
    }

    func restore(_ backup: String) throws {
        try importBackup(text: backup)
        favorites = loadFavorites()
        preferences = loadPreferences()
    }
}
