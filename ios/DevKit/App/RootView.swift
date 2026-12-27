// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

struct RootView: View {
    @Environment(AppModel.self) private var model

    var body: some View {
        @Bindable var model = model
        TabView(selection: $model.tab) {
            Tab("Tools", systemImage: "wrench.and.screwdriver", value: .tools) {
                NavigationStack(path: $model.path) {
                    HomeView().toolDestinations()
                }
            }
            Tab("Settings", systemImage: "gearshape", value: .settings) {
                NavigationStack { SettingsView() }
            }
            Tab(value: .search, role: .search) {
                SearchView()
            }
        }
        .tabBarMinimizeBehavior(.onScrollDown)
        .overlay(alignment: .top) { CopiedBadge().padding(.top, 52) }
        .sheet(isPresented: Binding { !model.preferences.welcomeSeen } set: { model.preferences.welcomeSeen = !$0 }) {
            WelcomeView()
        }
    }
}

extension View {
    func toolDestinations() -> some View {
        navigationDestination(for: Route.self) { ToolScreen(route: $0) }
    }
}

/// Confirms a copy, then goes away.
private struct CopiedBadge: View {
    @Environment(AppModel.self) private var model
    @State private var visible = false

    var body: some View {
        ZStack {
            if visible {
                Label("Copied", systemImage: "checkmark.circle.fill")
                    .font(.subheadline.weight(.semibold))
                    .padding(.horizontal, 18)
                    .padding(.vertical, 11)
                    .glassEffect()
                    .transition(.move(edge: .top).combined(with: .opacity))
            }
        }
        .allowsHitTesting(false)
        .animation(.snappy, value: visible)
        .sensoryFeedback(.success, trigger: model.copies)
        .task(id: model.copies) {
            guard model.copies > 0 else { return }
            visible = true
            AccessibilityNotification.Announcement("Copied").post()
            try? await Task.sleep(for: .seconds(1.4))
            if !Task.isCancelled { visible = false }
        }
    }
}
