import XCTest

/// The UIKit app, driven through its interface on iOS and Mac Catalyst: each tap of the button
/// counts into a label, and what is typed into the field is greeted by another once submitted.
final class CounterTests: XCTestCase {
    @MainActor
    func testTapsAreCounted() {
        let app = XCUIApplication()
        app.launch()
        let count = app.staticTexts["count"]
        XCTAssertTrue(count.waitForExistence(timeout: 10))
        XCTAssertEqual(count.label, "Count: 0")
        let increment = app.buttons["increment"]
        increment.tap()
        increment.tap()
        // What the app shows reaches the test through accessibility, which reports it later.
        XCTAssertTrue(count.wait(for: \.label, toEqual: "Count: 2", timeout: 5))
    }

    @MainActor
    func testTextIsGreeted() {
        let app = XCUIApplication()
        app.launch()
        let name = app.textFields["name"]
        XCTAssertTrue(name.waitForExistence(timeout: 10))
        name.tap()
        name.typeText("Ada\n")
        XCTAssertTrue(app.staticTexts["greeting"].wait(for: \.label, toEqual: "Hello, Ada", timeout: 5))
    }

    #if targetEnvironment(macCatalyst)
        /// On the Mac a scene's window shows its title.
        @MainActor
        func testWindowIsTitled() {
            let app = XCUIApplication()
            app.launch()
            XCTAssertTrue(app.windows["Counter"].waitForExistence(timeout: 10))
        }
    #endif
}
