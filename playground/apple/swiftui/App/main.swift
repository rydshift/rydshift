import RydshiftApple
import RydshiftMirror
import playground_swiftui

// The standard library's own panic locations, as the build's rustc placed them.
StdLocations.set(playground_swiftui.crate._stdLocations)

// A program's top-level code runs on the main thread, where SwiftUI does.
Process.run { () throws(Panic) in
    try playground_swiftui.crate.launch(MainThread())
}
