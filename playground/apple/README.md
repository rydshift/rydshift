# Apple playground

An AppKit app made from Rust. The crate in `rust/` opens a window through `rydshift::apple`, whose
button counts its clicks into a label, and `App/main.swift` calls its `launch` on the main thread.
`scripts/transpile.ts` translates the crate to Swift under `generated/`, a Swift package with a
module for the crate and one for each crate it uses, and generates `Playground.xcodeproj` from
`project.yml` with xcodegen. `UITests/` clicks the button and reads the label through XCUITest,
finding each control by its identifier.

```bash
pixi run apple:transpile    # translate the crate and generate the project
pixi run apple:test:macos   # translate, then the UI test on the Mac
```

A UI test drives the Mac only in Automation Mode; `docs/apple.md` says how to enable it once.
