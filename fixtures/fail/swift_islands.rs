//@ backend: swift
//@ flags: --islands
// The Swift back end hosts no islands, so a build that opts in to them is refused.
//~? ERROR rydshift: the Swift back end hosts no islands: build without `--islands`
pub fn nothing() {}
