import XCTest

/// The AppKit app, driven through its interface: each click of the button counts into the label.
final class CounterTests: XCTestCase {
    @MainActor
    func testClicksAreCounted() {
        let app = XCUIApplication()
        app.launch()
        let window = app.windows["Counter"]
        XCTAssertTrue(window.waitForExistence(timeout: 10))
        let count = window.staticTexts["count"]
        XCTAssertEqual(count.value as? String, "Count: 0")
        let increment = window.buttons["increment"]
        increment.click()
        increment.click()
        XCTAssertEqual(count.value as? String, "Count: 2")
    }
}
