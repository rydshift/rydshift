# Apple testground

Apps made from Rust through `rydshift::apple`, each a crate in `<app>/rust/` whose `launch`
`<app>/App/main.swift` calls on the main thread:

- `appkit/`, on the Mac: a window whose button counts its clicks into a label, whose field's text
  another label greets, and whose application delegate ends the app when its last window closes.
- `uikit/`, on iOS and Mac Catalyst: the same counter in each scene's window, and a field whose
  text is greeted once submitted, its delegate a Rust value.
- `swiftui/`, on the Mac, iOS and Mac Catalyst: a SwiftUI app whose window counts a button's
  presses, shows a toggle's state and greets what is typed into a field, its state SwiftUI's.
  Launched with `TESTGROUND_CASE`, it shows one case of views of the crate's nested in each other.

`scripts/transpile.ts <app>` translates the crate to Swift under `<app>/generated/`, a Swift
package with a module for the crate and one for each crate it uses, and generates the app's Xcode
project from `<app>/project.yml` with xcodegen. `<app>/UITests/` drives the app through XCUITest,
finding each control by its identifier.

```bash
pixi run apple:transpile:appkit   # translate the AppKit app and generate its project
pixi run apple:test:macos         # translate, then its UI tests on the Mac
pixi run apple:test:ios           # the UIKit app's on the iOS Simulator
pixi run apple:test:catalyst      # and on Mac Catalyst
pixi run apple:test:swiftui:macos # the SwiftUI app's on the Mac, then `:ios` and `:catalyst`
```

A UI test drives the Mac only in Automation Mode; `docs/apple.md` says how to enable it once.
