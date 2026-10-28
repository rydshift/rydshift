import RydshiftApple
import RydshiftMirror
import playground_apple

// A program's top-level code runs on the main thread, where AppKit does.
Process.run { () throws(Panic) in
    try playground_apple.crate.launch(MainThread())
}
