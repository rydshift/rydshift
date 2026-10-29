import RydshiftApple
import RydshiftMirror
import playground_swiftui

// A program's top-level code runs on the main thread, where SwiftUI does.
Process.run { () throws(Panic) in
    try playground_swiftui.crate.launch(MainThread())
}
