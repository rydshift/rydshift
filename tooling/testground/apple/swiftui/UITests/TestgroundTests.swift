import XCTest

/// The SwiftUI app, driven through its interface on the Mac, iOS and Mac Catalyst: each press of
/// the button counts into a label, the toggle's state is shown beside it, what is typed into the
/// field is greeted by another label, each row of the list keeps its toggle's state as rows are put
/// before it and taken away, Rust's futures run, one while the window is shown and one a button
/// spawns, and a label of the platform's own that SwiftUI hosts follows the count. Each case of views
/// of the crate's nested in each other is shown by a launch of its own.
final class TestgroundTests: XCTestCase {
    @MainActor
    private func launched() -> XCUIApplication {
        let app = launched(in: [:])
        XCTAssertTrue(app.staticTexts["count"].waitForExistence(timeout: 10))
        return app
    }

    /// The app launched with the case `name`.
    @MainActor
    private func launched(case name: String) -> XCUIApplication {
        launched(in: ["TESTGROUND_CASE": name])
    }

    /// The app launched in `environment`. The Mac opens no window where the launch before left one
    /// of a scene this one does not have, so what it left is not restored.
    @MainActor
    private func launched(in environment: [String: String]) -> XCUIApplication {
        let app = XCUIApplication()
        app.launchArguments = ["-ApplePersistenceIgnoreState", "YES"]
        app.launchEnvironment = environment
        app.launch()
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
        let switches = {
            self.press(control)
            let switched = XCTNSPredicateExpectation(predicate: NSPredicate(format: "value != %@", before ?? ""), object: control)
            return XCTWaiter().wait(for: [switched], timeout: 5) == .completed
        }
        // A simulator that stalls while it delivers a tap makes it a long press, which no switch takes.
        XCTAssertTrue(switches() || switches(), "\(identifier) is not switched")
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

    /// Asserts that the case `name` shows each text of `texts` in the label of its identifier.
    @MainActor
    private func showing(_ name: String, _ texts: KeyValuePairs<String, String>) {
        let app = launched(case: name)
        for (identifier, text) in texts {
            let label = app.staticTexts[identifier]
            XCTAssertTrue(label.waitForExistence(timeout: 10), "\(identifier) is not shown")
            shows(label, text)
        }
        XCTAssertFalse(app.staticTexts["unseen"].exists)
    }

    @MainActor
    func testViewsThatOwnWhatTheyShow() {
        showing("owning", ["named": "Ada", "listed": "[1, 2]", "computed": "Computed: 3", "celled": "Cell: 4"])
    }

    @MainActor
    func testReleasedViewsAreDropped() {
        let app = launched(case: "released")
        let dropping = app.staticTexts["dropping"]
        XCTAssertTrue(dropping.waitForExistence(timeout: 10))
        shows(app.staticTexts["holding"], "Held")
        let alive = app.staticTexts["alive"]
        press(app.buttons["refresh"])
        shows(alive, "Alive at 1")
        press(app.buttons["hide"])
        XCTAssertTrue(dropping.waitForNonExistence(timeout: 5))
        press(app.buttons["refresh"])
        press(app.buttons["refresh"])
        shows(alive, "Dropped at 3")
    }

    @MainActor
    func testViewsSpecializedAtTheirArguments() {
        showing("specializing", ["number": "Number: 5", "words": "Text: five"])
    }

    @MainActor
    func testViewsBoundedByTraitsOfRust() {
        showing("bounded", ["shown-number": "Shown: 6", "shown-words": "Shown: six", "described": "yes c", "counted": "3: 6"])
    }

    @MainActor
    func testViewsThatKeepState() {
        let app = launched(case: "stateful")
        let first = app.staticTexts["pressed-first"]
        XCTAssertTrue(first.waitForExistence(timeout: 10))
        shows(first, "First: 0")
        press(app.buttons["press-first"])
        press(app.buttons["press-first"])
        press(app.buttons["press-second"])
        shows(first, "First: 2")
        shows(app.staticTexts["pressed-second"], "Second: 1")
        shows(app.staticTexts["stacked"], "Dropping")
    }

    @MainActor
    func testViewsAroundOtherViews() {
        showing(
            "around",
            [
                "copied": "Copied", "cloned": "Cloned", "around-named": "Around", "around-dropping": "Dropping",
                "around-first": "Pair", "around-second": "Dropping", "around-twice": "Dropping",
            ])
    }

    @MainActor
    func testBodiesThatAreViewsOfTheCrate() {
        showing("bodies", ["given": "Dropping", "paired-first": "First", "paired-second": "Dropping"])
    }

    @MainActor
    func testOptionalViews() {
        showing("optionals", ["present": "Dropping", "some-first": "Some", "some-second": "Dropping"])
    }

    @MainActor
    func testGenericCodeThatTakesViews() {
        showing("taken", ["framed": "Dropping", "framed-first": "Framed", "framed-second": "Dropping", "framed-shown": "Shown: 7"])
    }

    @MainActor
    func testGenericCodeThatKeepsViews() {
        showing(
            "kept",
            [
                "same": "Dropping", "lent": "Dropping", "asked": "Dropping", "first": "Dropping", "kept": "Dropping", "made": "Dropping",
                "chosen": "Dropping", "same-first": "Same", "same-second": "Dropping",
            ])
    }

    @MainActor
    func testViewsInThePlatformsOwn() {
        showing("placed", ["row-0": "Dropping", "row-1": "Dropping", "either": "Dropping", "either-direct": "Dropping"])
    }

    @MainActor
    func testModifiedViews() {
        showing(
            "modified",
            [
                "modified-first": "Pair", "modified-second": "Dropping", "modified-some": "Dropping", "modified-given": "Dropping",
                "hidden": "Dropping", "hidden-direct": "Dropping", "hidden-first": "Hidden", "hidden-second": "Dropping", "plain": "Plain",
            ])
    }

    @MainActor
    func testAnAppThatOwnsWhatRustDrops() {
        let app = launched(case: "owning-app")
        let owned = app.staticTexts["owned"]
        XCTAssertTrue(owned.waitForExistence(timeout: 10))
        shows(owned, "Owned")
    }
}
