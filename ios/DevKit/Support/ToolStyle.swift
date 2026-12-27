// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import SwiftUI

enum ToolCategory: Int32, CaseIterable, Identifiable {
    case network, security, data, text, design

    var id: Self { self }

    var title: String {
        switch self {
        case .network: "Network"
        case .security: "Security"
        case .data: "Data"
        case .text: "Text & Time"
        case .design: "Design"
        }
    }

    /// The category colors of the Android app.
    var color: Color {
        switch self {
        case .network: Color(rgb: 0x0C9A76)
        case .security: Color(rgb: 0xE0593A)
        case .data: Color(rgb: 0xD08C00)
        case .text: Color(rgb: 0x4A74E8)
        case .design: Color(rgb: 0xC8439A)
        }
    }
}

extension Tool: Identifiable {
    var kind: ToolCategory { ToolCategory(rawValue: category) ?? .network }

    var symbol: String {
        switch id {
        case 1: "point.3.connected.trianglepath.dotted"
        case 2: "number"
        case 3: "character.textbox"
        case 4: "tag.fill"
        case 5: "clock.fill"
        case 6: "asterisk"
        case 7: "arrow.left.arrow.right"
        case 8: "calendar.badge.clock"
        case 9: "archivebox.fill"
        case 10: "curlybraces"
        case 11: "lock.fill"
        case 12: "paintpalette.fill"
        case 13: "circle.lefthalf.filled"
        case 14: "key.horizontal.fill"
        case 15: "plus.forwardslash.minus"
        case 16: "qrcode"
        case 17: "paperplane.fill"
        case 18: "dot.radiowaves.left.and.right"
        case 19: "checkmark.shield.fill"
        case 20: "01.square.fill"
        case 21: "ellipsis.rectangle.fill"
        case 22: "link"
        case 23: "textformat"
        case 24: "globe"
        case 25: "percent"
        case 26: "book.fill"
        default: "wrench.fill"
        }
    }
}

extension Color {
    init(rgb: UInt32) {
        self.init(
            red: Double(rgb >> 16 & 0xFF) / 255,
            green: Double(rgb >> 8 & 0xFF) / 255,
            blue: Double(rgb & 0xFF) / 255
        )
    }

    /// `#RRGGBB` in sRGB, for the engines.
    var hex: String {
        let c = resolve(in: EnvironmentValues())
        let byte = { (v: Float) in Int((min(max(v, 0), 1) * 255).rounded()) }
        return String(format: "#%02X%02X%02X", byte(c.red), byte(c.green), byte(c.blue))
    }
}

func hexName(_ rgb: UInt32) -> String {
    String(format: "#%06X", rgb)
}
