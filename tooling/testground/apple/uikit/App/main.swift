import RydshiftApple
import RydshiftMirror
import testground_uikit

// The standard library's own panic locations, as the build's rustc placed them.
StdLocations.set(testground_uikit.crate._stdLocations)

// A program's top-level code runs on the main thread, where UIKit does.
Process.run { () throws(Panic) in
    try testground_uikit.crate.launch(MainThread())
}
