import RydshiftApple
import RydshiftMirror
import playground_uikit

// The standard library's own panic locations, as the build's rustc placed them.
StdLocations.set(playground_uikit.crate._stdLocations)

// A program's top-level code runs on the main thread, where UIKit does.
Process.run { () throws(Panic) in
    try playground_uikit.crate.launch(MainThread())
}
