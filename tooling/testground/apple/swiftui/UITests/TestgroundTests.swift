import XCTest

/// The SwiftUI app, driven through its interface on the Mac, iOS and Mac Catalyst: each press of
/// the button counts into a label, the toggle's state is shown beside it, what is typed into the
/// field is greeted by another label, each row of the list keeps its toggle's state as rows are put
/// before it and taken away, Rust's futures run, one while the window is shown and one a button
/// spawns, and a label of the platform's own that SwiftUI hosts follows the count.
final class TestgroundTests: XCTestCase {
    @MainActor
    private func launched() -> XCUIApplication {
        let app = XCUIApplication()
        app.launch()
        XCTAssertTrue(app.staticTexts["count"].waitForExistence(timeout: 10))
        return app
    }

    /// Waits until `element` shows `text`: what the app shows reaches the test through
    /// accessibility, which reports it later, as a label on iOS and a value on the Mac.
    @MainActor
    private func shows(_ element: XCUIElement, _ text: String) {
        let shown = XCTNSPredicateExpectation(predicate: NSPredicate(format: "label == %@ OR value == %@", text, text), object: element)
        XCTAssertEqual(XCTWaiter().wait(for: [shown], timeout: 5), .completed, "\(element) does not show \(text)")
    }

    @MainActor
    private func press(_ element: XCUIElement) {
        #if os(macOS)
            element.click()
        #else
            element.tap()
        #endif
    }

    /// Switches the toggle of `identifier`, and waits until it is switched: a checkbox on the Mac,
    /// and on iOS and Mac Catalyst a switch beside the toggle's label, which a tap of the label
    /// misses.
    @MainActor
    private func flip(_ app: XCUIApplication, _ identifier: String) {
        #if os(macOS)
            let control = app.checkBoxes[identifier]
        #else
            let control = app.switches[identifier].switches.firstMatch
        #endif
        XCTAssertTrue(control.waitForExistence(timeout: 5))
        let before = control.value as? String
        press(control)
        let switched = XCTNSPredicateExpectation(predicate: NSPredicate(format: "value != %@", before ?? ""), object: control)
        XCTAssertEqual(XCTWaiter().wait(for: [switched], timeout: 5), .completed, "\(identifier) is not switched")
    }

    @MainActor
    func testPressesAreCounted() {
        let app = launched()
        let count = app.staticTexts["count"]
        shows(count, "Count: 0")
        let increment = app.buttons["increment"]
        press(increment)
        press(increment)
        shows(count, "Count: 2")
    }

    @MainActor
    func testToggleIsShown() {
        let app = launched()
        let state = app.staticTexts["state"]
        shows(state, "Off")
        flip(app, "enabled")
        shows(state, "On")
    }

    @MainActor
    func testRowsKeepTheirState() {
        let app = launched()
        flip(app, "toggle-0")
        shows(app.staticTexts["state-0"], "On")
        // A row put before it leaves row 0 as it was, and is a row of its own.
        press(app.buttons["insert"])
        XCTAssertTrue(app.staticTexts["state--1"].waitForExistence(timeout: 5))
        shows(app.staticTexts["state--1"], "Off")
        shows(app.staticTexts["state-0"], "On")
        // Taking rows away takes them, and leaves the next as it was.
        press(app.buttons["remove"])
        press(app.buttons["remove"])
        XCTAssertTrue(app.staticTexts["state-0"].waitForNonExistence(timeout: 5))
        shows(app.staticTexts["state-1"], "Off")
    }

    @MainActor
    func testTextIsGreeted() {
        let app = launched()
        let name = app.textFields["name"]
        press(name)
        name.typeText("Ada")
        shows(app.staticTexts["greeting"], "Hello, Ada")
    }

    @MainActor
    func testFuturesRun() {
        let app = launched()
        shows(app.staticTexts["waited"], "Waited: 1")
        shows(app.staticTexts["spawned"], "Spawned: waiting")
        press(app.buttons["spawn"])
        shows(app.staticTexts["spawned"], "Spawned: done")
    }

    @MainActor
    func testHostedLabelFollowsTheCount() {
        let app = launched()
        let hosted = app.staticTexts["hosted"]
        XCTAssertTrue(hosted.waitForExistence(timeout: 5))
        shows(hosted, "Hosted: 0")
        press(app.buttons["increment"])
        shows(hosted, "Hosted: 1")
    }
}
