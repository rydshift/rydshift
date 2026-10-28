import RydshiftApple
import RydshiftMirror
import playground_uikit

// A program's top-level code runs on the main thread, where UIKit does.
Process.run { () throws(Panic) in
    try playground_uikit.crate.launch(MainThread())
}
