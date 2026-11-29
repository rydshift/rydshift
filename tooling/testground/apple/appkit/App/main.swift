import RydshiftApple
import RydshiftMirror
import testground_appkit

// The standard library's own panic locations, as the build's rustc placed them.
StdLocations.set(testground_appkit.crate._stdLocations)

// A program's top-level code runs on the main thread, where AppKit does.
Process.run { () throws(Panic) in
    try testground_appkit.crate.launch(MainThread())
}
