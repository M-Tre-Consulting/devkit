// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

/// One tool, with what all tools share: title, favorite star, keyboard handling.
struct ToolScreen: View {
    @Environment(AppModel.self) private var model
    var route: Route

    var body: some View {
        Form { Group { content }.listRowBackground(Color(.cell)) }
            .canvas()
            .listSectionSpacing(.compact)
            .scrollDismissesKeyboard(.interactively)
            .navigationTitle(model.tool(route.tool)?.title ?? "")
            .navigationBarTitleDisplayMode(.inline)
            .toolbar {
                let isFavorite = model.favorites.contains(route.tool)
                Button(isFavorite ? "Remove from Favorites" : "Add to Favorites", systemImage: isFavorite ? "star.fill" : "star") {
                    model.toggleFavorite(route.tool)
                }
                .tint(isFavorite ? .yellow : nil)
                .contentTransition(.symbolEffect(.replace))
                .sensoryFeedback(.selection, trigger: isFavorite)
                .accessibilityIdentifier("star")
            }
            .task {
                // After the transition: the list behind it would jump.
                try? await Task.sleep(for: .milliseconds(500))
                if !Task.isCancelled { model.opened(route.tool) }
            }
    }

    @ViewBuilder private var content: some View {
        let prefill = route.prefill
        switch route.tool {
        case 1: SubnetTool(prefill)
        case 2: HashTool(prefill, algorithm: model.preferences.hashAlgorithm)
        case 3: Base64Tool(prefill)
        case 4: UuidTool(version: model.preferences.uuidVersion)
        case 5: TimestampTool(prefill)
        case 6: RegexTool(prefill)
        case 7: JsonYamlTool(prefill)
        case 8: CronTool(prefill)
        case 9: GzipTool(prefill)
        case 10: FormatterTool(prefill)
        case 11: ChmodTool(prefill)
        case 12: ColorTool(prefill)
        case 13: ContrastTool(prefill)
        case 14: JwtTool(prefill)
        case 15: DiffTool(prefill)
        case 16: QrTool(prefill)
        case 17: HttpTool(prefill)
        case 18: LanTool(prefill)
        case 19: TlsTool(prefill)
        case 20: NumberTool(prefill)
        case 21: PasswordTool()
        case 22: UrlTool(prefill)
        case 23: TextTool(prefill)
        case 24: DnsTool(prefill)
        case 25: EncoderTool(prefill)
        case 26: ReferenceTool()
        default: ContentUnavailableView("Unknown tool", systemImage: "questionmark")
        }
    }
}
