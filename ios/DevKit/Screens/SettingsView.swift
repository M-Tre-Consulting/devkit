// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

import UniformTypeIdentifiers

let hashNames = ["MD5", "SHA-1", "SHA-256", "SHA-512", "BLAKE2b", "BLAKE3"]
let uuidNames = ["v1 time", "v4 random", "v7 sortable"]

struct SettingsView: View {
    @Environment(AppModel.self) private var model
    @State private var importing = false
    @State private var message: String?

    var body: some View {
        @Bindable var model = model
        Form {
            Group {
                Section("Appearance") {
                    MenuRow(title: "Theme", options: ["System", "Light", "Dark"], selection: $model.preferences.theme)
                }
                Section {
                    MenuRow(title: "Hash algorithm", options: hashNames, selection: $model.preferences.hashAlgorithm)
                    MenuRow(title: "UUID version", options: uuidNames, selection: $model.preferences.uuidVersion)
                    MenuRow(
                        title: "First timestamp format",
                        options: ["ISO 8601", "RFC 3339", "RFC 2822", "Unix seconds", "Unix milliseconds"],
                        selection: $model.preferences.timestampFormat
                    )
                } header: {
                    Text("Defaults")
                } footer: {
                    Text("What the tools start with.")
                }
                Section {
                    ShareLink(item: BackupFile(), preview: SharePreview("DevKit backup")) {
                        Label("Export settings", systemImage: "square.and.arrow.up")
                    }
                    Button("Import from a file", systemImage: "folder") { importing = true }
                    HStack {
                        Label("Import from the clipboard", systemImage: "clipboard")
                        Spacer()
                        PasteIcon { restore($0) }
                    }
                } header: {
                    Text("Your data")
                } footer: {
                    Text("Settings and favorites, in the same format as DevKit for Android.")
                }
                Section {
                    Button("Permissions in iOS Settings", systemImage: "network") {
                        if let url = URL(string: UIApplication.openSettingsURLString) { UIApplication.shared.open(url) }
                    }
                    Button("Show the introduction", systemImage: "sparkles") { model.preferences.welcomeSeen = false }
                    NavigationLink { AboutView() } label: { Label("About DevKit", systemImage: "info.circle") }
                }
            }
            .listRowBackground(Color(.cell))
        }
        .canvas()
        .navigationTitle("Settings")
        .fileImporter(isPresented: $importing, allowedContentTypes: [.json, .plainText]) { picked in
            guard case .success(let url) = picked else { return }
            let access = url.startAccessingSecurityScopedResource()
            defer { if access { url.stopAccessingSecurityScopedResource() } }
            restore((try? String(contentsOf: url, encoding: .utf8)) ?? "")
        }
        .alert(message ?? "", isPresented: Binding { message != nil } set: { if !$0 { message = nil } }) {}
    }

    private func restore(_ text: String) {
        do {
            try model.restore(text)
            message = "Settings and favorites restored"
        } catch {
            message = error.reason
        }
    }
}

private struct BackupFile: Transferable {
    static var transferRepresentation: some TransferRepresentation {
        DataRepresentation(exportedContentType: .json) { _ in Data(exportBackup().utf8) }
            .suggestedFileName("DevKit backup.json")
    }
}

struct AboutView: View {
    private let version = Bundle.main.infoDictionary?["CFBundleShortVersionString"] as? String ?? ""

    var body: some View {
        List {
            Group {
                Section {
                    VStack(spacing: 10) {
                        AppGlyph(size: 88)
                        Text("DevKit").font(.title.bold())
                        Text("Version \(version)").font(.subheadline).foregroundStyle(.secondary)
                        Text("A pocket workbench for developers, made by M-Tre Consulting.")
                            .font(.subheadline)
                            .multilineTextAlignment(.center)
                    }
                    .frame(maxWidth: .infinity)
                    .listRowBackground(Color.clear)
                }
                Section("Privacy") {
                    Text("No accounts, ads or analytics. Only the network tools connect anywhere, and only to the host you enter or the DNS server you choose. Everything else stays on this iPhone.")
                    Link("Privacy policy", destination: URL(string: "https://mtre-consulting.it/privacy/devkit")!)
                }
                Section("Open source") {
                    Text("The engines are written in Rust and shared with DevKit for Android. The interface is native SwiftUI.")
                    Link("Source code", destination: URL(string: "https://github.com/M-Tre-Consulting/devkit")!)
                }
                Section("Licenses") {
                    Text("DevKit is licensed under the Apache License 2.0. The passphrase word list is the English list of BIP-39, MIT License. The Rust libraries are listed in the source code.")
                        .font(.footnote)
                        .foregroundStyle(.secondary)
                }
            }
            .listRowBackground(Color(.cell))
        }
        .canvas()
        .navigationTitle("About")
        .navigationBarTitleDisplayMode(.inline)
    }
}

/// The app icon, drawn.
struct AppGlyph: View {
    var size: CGFloat

    var body: some View {
        Image(.glyph)
            .resizable()
            .foregroundStyle(.white)
            .padding(size * 0.2)
            .frame(width: size, height: size)
            .background(
                LinearGradient(colors: [Color(rgb: 0x8269CC), Color(rgb: 0x553D97)], startPoint: .top, endPoint: .bottom),
                in: .rect(cornerRadius: size * 0.225, style: .continuous)
            )
            .accessibilityHidden(true)
    }
}
