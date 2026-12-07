import RydshiftMirror

/// Where the tests call a method of `FromIterator`, `Sum`, `Product` or `Extend`.
let gatheringCall = Location(file: "gathering.rs", line: 1, column: 1)
