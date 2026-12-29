import XCTest

/// The app's main journeys, on the simulator. They need the network (Muse's sign-in page) but no Muse account.
final class UITests: XCTestCase {
    private let app = XCUIApplication()

    override func setUp() { continueAfterFailure = false }

    private func shot(_ name: String) {
        let a = XCTAttachment(screenshot: app.screenshot())
        a.name = name
        a.lifetime = .keepAlways
        add(a)
    }

    private func allowNotifications() {
        let b = XCUIApplication(bundleIdentifier: "com.apple.springboard").buttons["Allow"]
        if b.waitForExistence(timeout: 4) { b.tap() }
    }

    private func name(_ text: String, _ button: String) {
        let field = app.alerts.textFields.firstMatch
        XCTAssert(field.waitForExistence(timeout: 5))
        field.tap()
        field.typeText(text)
        app.alerts.buttons[button].tap()
    }

    func testAccountsSplitAndRemove() {
        app.launch()
        // A clean start: remove what an earlier run left.
        while app.buttons["More"].firstMatch.waitForExistence(timeout: 2) { removeFirst() }
        shot("1 welcome")
        app.buttons["Add your first account"].tap()
        name("Work", "Add")
        allowNotifications()
        let form = app.webViews.textFields.firstMatch
        XCTAssert(form.waitForExistence(timeout: 25), "Muse's sign-in form shows")
        XCTAssertFalse(app.webViews.buttons["Download apps"].exists, "the page is clean")
        XCTAssert(app.webViews.links["Terms"].exists)
        sleep(1)
        shot("2 sign in")

        app.buttons["Work"].tap()
        app.buttons["Add account"].tap()
        name("Personal", "Add")
        XCTAssert(app.buttons["Personal"].waitForExistence(timeout: 5))
        app.buttons["Show two at once"].tap()
        XCTAssert(app.buttons["Work"].waitForExistence(timeout: 5) && app.buttons["Personal"].exists, "both bars show")
        sleep(6)
        shot("3 two at once")
        app.webViews.textFields.firstMatch.tap()
        sleep(2)
        shot("4 typing with two")
        app.webViews.textFields.firstMatch.typeText("not-an-email\n")
        sleep(3)
        shot("5 error")
        XCUIDevice.shared.orientation = .landscapeLeft
        sleep(3)
        shot("6 on its side")
        XCUIDevice.shared.orientation = .portrait
        sleep(2)
        app.buttons["Show one account"].tap()

        // Kept after a restart.
        app.terminate()
        app.launch()
        XCTAssert(app.buttons["More"].firstMatch.waitForExistence(timeout: 5))
        app.buttons["More"].firstMatch.tap()
        sleep(1)
        shot("7 menu")
        app.buttons["Rename"].tap()
        name(" 2", "Save")
        sleep(1)
        shot("8 renamed")
        removeFirst()
        XCTAssert(app.buttons["More"].firstMatch.waitForExistence(timeout: 5), "the other account shows")
        removeFirst()
        XCTAssert(app.buttons["Add your first account"].waitForExistence(timeout: 5))
    }

    private func removeFirst() {
        app.buttons["More"].firstMatch.tap()
        app.buttons["Remove…"].tap()
        app.alerts.buttons["Remove"].tap()
        sleep(1)
    }
}
