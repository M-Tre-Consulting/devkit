// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

@main
struct DevKitApp: App {
    @UIApplicationDelegateAdaptor private var delegate: AppDelegate
    @State private var model = AppModel.shared

    var body: some Scene {
        WindowGroup {
            RootView()
                .environment(model)
                .preferredColorScheme(model.colorScheme)
        }
    }
}

/// Home Screen quick actions, which SwiftUI has no API for.
final class AppDelegate: NSObject, UIApplicationDelegate {
    func application(
        _ application: UIApplication,
        configurationForConnecting session: UISceneSession,
        options: UIScene.ConnectionOptions
    ) -> UISceneConfiguration {
        if let item = options.shortcutItem { AppModel.shared.open(item) }
        let configuration = UISceneConfiguration(name: nil, sessionRole: session.role)
        configuration.delegateClass = SceneDelegate.self
        return configuration
    }
}

final class SceneDelegate: NSObject, UIWindowSceneDelegate {
    func windowScene(_ scene: UIWindowScene, performActionFor item: UIApplicationShortcutItem) async -> Bool {
        AppModel.shared.open(item)
        return true
    }

    /// The actions follow what the person uses, so they are refreshed on the way out.
    func sceneWillResignActive(_ scene: UIScene) {
        let model = AppModel.shared
        let ids = model.favorites + model.recents.filter { !model.favorites.contains($0) }
        UIApplication.shared.shortcutItems = ids.prefix(4).compactMap(model.tool).map {
            UIApplicationShortcutItem(
                type: "tool",
                localizedTitle: $0.title,
                localizedSubtitle: nil,
                icon: UIApplicationShortcutIcon(systemImageName: $0.symbol),
                userInfo: ["id": NSNumber(value: $0.id)]
            )
        }
    }
}
