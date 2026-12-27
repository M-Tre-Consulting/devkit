// SPDX-License-Identifier: Apache-2.0
// Copyright 2026 M-Tre Consulting

import XCTest

/// Drives the real app: input typed on the keyboard, results read from the screen. The engines
/// have their own tests in crates/core.
@MainActor
class DevKitTestCase: XCTestCase {
    let app = XCUIApplication()

    override func setUp() async throws { continueAfterFailure = false }

    func open(tool: Int = 0, file: StaticString = #filePath, line: UInt = #line) {
        app.launchArguments = ["-CleanStart", "YES", "-StartTool", "\(tool)"]
        app.launch()
        XCTAssertTrue(app.navigationBars.firstMatch.waitForExistence(timeout: 20), file: file, line: line)
    }

    func element(_ id: String) -> XCUIElement { app.descendants(matching: .any)[id].firstMatch }

    /// Scrolls until the element can be tapped.
    @discardableResult
    func find(_ id: String, wait: TimeInterval = 3, file: StaticString = #filePath, line: UInt = #line) -> XCUIElement {
        let found = element(id)
        if !found.waitForExistence(timeout: wait) || !found.isHittable {
            for _ in 0..<8 where !(found.exists && found.isHittable) { app.swipeUp(velocity: .slow) }
        }
        XCTAssertTrue(found.exists, "\(id) is not on screen", file: file, line: line)
        return found
    }

    func type(_ text: String, into title: String) {
        let clear = element("clear-\(title)")
        if clear.exists { clear.tap() }
        let input = find("input-\(title)")
        input.tap()
        input.typeText(text)
    }

    func hideKeyboard() {
        if app.keyboards.firstMatch.exists { app.swipeDown(velocity: .slow) }
        if app.keyboards.firstMatch.exists, app.toolbars.buttons["Done"].exists { app.toolbars.buttons["Done"].tap() }
    }

    func expect(_ id: String, contains text: String, wait: TimeInterval = 3, file: StaticString = #filePath, line: UInt = #line) {
        let found = find(id, wait: wait, file: file, line: line)
        XCTAssertTrue(found.label.contains(text), "\(id) shows \"\(found.label)\", not \"\(text)\"", file: file, line: line)
    }

    func keep(_ name: String) {
        let shot = XCTAttachment(screenshot: app.screenshot())
        shot.name = name
        shot.lifetime = .keepAlways
        add(shot)
    }
}

final class TypingTests: DevKitTestCase {
    func testHash() {
        open(tool: 2)
        type("abc", into: "Text")
        hideKeyboard()
        expect("value-Hex", contains: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad")
    }

    func testBase64AndBack() {
        open(tool: 3)
        type("DevKit", into: "Text")
        hideKeyboard()
        expect("output-Base64 result", contains: "RGV2S2l0")
        app.segmentedControls.buttons["Decode"].tap()
        expect("output-Decoded text", contains: "DevKit")
    }

    /// Fails if the keyboard turns straight quotes into curly ones.
    func testQuotesStayStraight() {
        open(tool: 7)
        type("{\"a--b\": \"it's\"}", into: "JSON")
        hideKeyboard()
        expect("output-YAML result", contains: "a--b: it's")
    }

    func testFormatter() {
        open(tool: 10)
        type("{\"a\":[1,2]}", into: "Source")
        hideKeyboard()
        expect("output-Formatted", contains: "\n    1,")
    }

    func testErrorsAreShown() {
        open(tool: 1)
        type("300.1.1.1/24", into: "IPv4 address with prefix or mask")
        XCTAssertTrue(element("error").waitForExistence(timeout: 3))
    }

    func testTotp() {
        open(tool: 16)
        app.segmentedControls.buttons["2FA code"].tap()
        type("JBSWY3DPEHPK3PXP\n", into: "Secret key")
        let code = find("totp")
        XCTAssertEqual(code.label.filter(\.isNumber).count, 6)
        XCTAssertTrue(element("qr").exists)
        keep("totp")
    }

    func testDiff() {
        open(tool: 15)
        find("Try an example").tap()
        XCTAssertTrue(app.staticTexts["+2"].waitForExistence(timeout: 3))
        XCTAssertTrue(app.staticTexts["-2"].exists)
        keep("diff")
    }
}

final class TappingTests: DevKitTestCase {
    func testChmodKeepsTheStickyBit() {
        open(tool: 11)
        find("chmod-9").tap()
        expect("value-Octal", contains: "1755")
        expect("value-Symbolic", contains: "-rwxr-xr-t")
        expect("value-Command", contains: "chmod 1755 <file>")
        keep("chmod")
    }

    func testFlippingABit() {
        open(tool: 20)
        find("bit-0").tap()
        app.swipeDown()
        expect("value-Decimal", contains: "43")
    }

    func testPasswordChanges() {
        open(tool: 21)
        let first = find("secret").label
        XCTAssertEqual(first.count, 20)
        find("generate").tap()
        XCTAssertNotEqual(find("secret").label, first)
        app.segmentedControls.buttons["Phrase"].tap()
        XCTAssertTrue(find("secret").label.contains("-") || find("secret").label.contains(" "))
    }

    func testUuids() {
        open(tool: 4)
        XCTAssertEqual(app.descendants(matching: .any).matching(identifier: "uuid").count, 5)
        app.segmentedControls.buttons["v1 time"].tap()
        XCTAssertFalse(element("error").exists)
        XCTAssertEqual(find("uuid").label.dropFirst(14).first, "1")
    }

    func testRegexAndCron() {
        open(tool: 6)
        XCTAssertTrue(find("match").exists)
        open(tool: 8)
        XCTAssertFalse(find("cron-meaning").label.isEmpty)
        app.buttons["0 0 * * *"].tap()
        keep("cron")
    }

    func testCopying() {
        open(tool: 1)
        find("value-Netmask").tap()
        XCTAssertTrue(app.staticTexts["Copied"].waitForExistence(timeout: 3) || element("Copied").exists)
        keep("copied")
    }

    func testFavoritesAndRecents() {
        open()
        find("tool-17").tap()
        app.buttons["star"].tap()
        sleep(1)
        app.navigationBars.buttons.firstMatch.tap()
        XCTAssertTrue(element("favorite-17").waitForExistence(timeout: 3))
        XCTAssertTrue(element("card-21").exists)
        keep("home-used")
    }

    func testSmartPaste() {
        UIPasteboard.general.string = "curl -X POST https://httpbin.org/post -H 'X-Test: 1' -d '{\"a\":1}'"
        open()
        app.buttons["Paste"].firstMatch.tap()
        let row = element("suggestion-17")
        XCTAssertTrue(row.waitForExistence(timeout: 5))
        keep("smart-paste")
        row.tap()
        XCTAssertTrue(app.staticTexts["POST"].waitForExistence(timeout: 3) || app.buttons["Method, POST"].exists)
        keep("curl-imported")
    }

    func testPasteIntoAField() {
        UIPasteboard.general.string = "  10.1.2.3/16\n"
        open(tool: 1)
        app.buttons["Paste"].firstMatch.tap()
        expect("value-Network", contains: "10.1.0.0/16", wait: 5)
        keep("pasted")
    }

    /// The paste control has come up empty or without a size before.
    func testPasteIsOnEveryField() {
        UIPasteboard.general.string = "10.1.2.3/16"
        for tool in [17, 3, 2, 14, 7, 1, 12] {
            open(tool: tool)
            let paste = app.buttons["Paste"].firstMatch
            XCTAssertTrue(paste.waitForExistence(timeout: 3), "tool \(tool)")
            XCTAssertTrue(paste.isHittable, "tool \(tool)")
            XCTAssertGreaterThanOrEqual(paste.frame.height, 30, "tool \(tool)")
        }
    }

    func testSearchRecognizesData() {
        open()
        app.tabBars.buttons["Search"].tap()
        let field = app.searchFields.firstMatch
        XCTAssertTrue(field.waitForExistence(timeout: 5))
        field.tap()
        field.typeText("10.0.0.0/8")
        XCTAssertTrue(element("suggestion-1").waitForExistence(timeout: 3))
        keep("search")
    }

    func testWelcomeAndSettings() {
        open()
        app.tabBars.buttons["Settings"].tap()
        XCTAssertTrue(app.staticTexts["Theme"].waitForExistence(timeout: 3) || app.buttons["Theme, System"].exists)
        keep("settings")
        find("Show the introduction").tap()
        XCTAssertTrue(element("get-started").waitForExistence(timeout: 5))
        sleep(1)
        keep("welcome")
        element("get-started").tap()
        find("About DevKit").tap()
        XCTAssertTrue(app.links["Source code"].waitForExistence(timeout: 3) || app.buttons["Source code"].exists)
        keep("about")
    }
}

/// Needs a network with Internet access.
final class NetworkTests: DevKitTestCase {
    func testHttp() {
        open(tool: 17)
        type("https://example.com", into: "Request")
        hideKeyboard()
        find("run").tap()
        expect("status", contains: "200", wait: 20)
        keep("http")
    }

    func testDns() {
        open(tool: 24)
        find("run").tap()
        XCTAssertTrue(element("record").waitForExistence(timeout: 15))
        keep("dns")
    }

    func testTls() {
        open(tool: 19)
        find("run").tap()
        XCTAssertTrue(element("notice").waitForExistence(timeout: 20))
        XCTAssertTrue(app.staticTexts["github.com is trusted and the certificate matches."].exists)
        keep("tls")
    }

    func testTlsExpired() {
        open(tool: 19)
        app.buttons["expired.badssl.com"].tap()
        find("run").tap()
        XCTAssertTrue(element("error").waitForExistence(timeout: 20))
        keep("tls-expired")
    }

    func testLan() {
        open(tool: 18)
        find("run").tap()
        XCTAssertTrue(element("host").waitForExistence(timeout: 40))
        keep("lan-hosts")
        element("host").tap()
        XCTAssertTrue(app.staticTexts.matching(NSPredicate(format: "label CONTAINS 'ports open on'")).firstMatch.waitForExistence(timeout: 30))
        keep("lan-ports")
    }
}

/// Every tool opens from Home and has something on it. In halves, to run side by side.
final class AllToolsTests: DevKitTestCase {
    func testFirstHalf() { visit([1, 17, 18, 19, 24, 26, 2, 4, 11, 14, 21, 3, 7]) }
    func testSecondHalf() { visit([9, 10, 20, 22, 25, 5, 6, 8, 15, 23, 12, 13, 16]) }

    private func visit(_ tools: [Int]) {
        open()
        for tool in tools {
            find("tool-\(tool)").tap()
            XCTAssertTrue(app.buttons["star"].waitForExistence(timeout: 5), "tool \(tool)")
            XCTAssertFalse(app.staticTexts["Unknown tool"].exists)
            XCTAssertGreaterThan(app.cells.count, 1, "tool \(tool)")
            app.navigationBars.buttons.firstMatch.tap()
        }
    }
}
