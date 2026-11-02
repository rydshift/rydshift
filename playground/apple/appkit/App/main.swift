import RydshiftApple
import RydshiftMirror
import playground_appkit

// The standard library's own panic locations, as the build's rustc placed them.
StdLocations.set(playground_appkit.crate._stdLocations)

// A program's top-level code runs on the main thread, where AppKit does.
Process.run { () throws(Panic) in
    try playground_appkit.crate.launch(MainThread())
}
