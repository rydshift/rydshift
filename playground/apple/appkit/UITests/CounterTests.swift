import XCTest

/// The AppKit app, driven through its interface: each click of the button counts into a label,
/// what is typed into the field is greeted by another, and closing the window ends the app.
final class CounterTests: XCTestCase {
    /// The app's window, once it is open.
    @MainActor
    private func launched() -> (XCUIApplication, XCUIElement) {
        let app = XCUIApplication()
        app.launch()
        let window = app.windows["Counter"]
        XCTAssertTrue(window.waitForExistence(timeout: 10))
        return (app, window)
    }

    /// Waits until `element` shows `value`: what the app shows reaches the test through
    /// accessibility, which reports it later.
    @MainActor
    private func shows(_ element: XCUIElement, _ value: String) {
        let shown = XCTNSPredicateExpectation(predicate: NSPredicate(format: "value == %@", value), object: element)
        XCTAssertEqual(XCTWaiter().wait(for: [shown], timeout: 5), .completed, "\(element) does not show \(value)")
    }

    @MainActor
    func testClicksAreCounted() {
        let (_, window) = launched()
        let count = window.staticTexts["count"]
        XCTAssertEqual(count.value as? String, "Count: 0")
        let increment = window.buttons["increment"]
        increment.click()
        increment.click()
        shows(count, "Count: 2")
    }

    @MainActor
    func testTextIsGreeted() {
        let (_, window) = launched()
        let name = window.textFields["name"]
        name.click()
        name.typeText("Ada")
        shows(window.staticTexts["greeting"], "Hello, Ada")
    }

    @MainActor
    func testClosingTheLastWindowEndsTheApp() {
        let (app, window) = launched()
        window.buttons[XCUIIdentifierCloseWindow].click()
        XCTAssertTrue(app.wait(for: .notRunning, timeout: 10))
    }
}
