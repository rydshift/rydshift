//@ backend: swift
// A library the Swift back end is asked to package, which it does not describe to any registry.

//~? ERROR rydshift: the Swift back end packages no library

pub fn nothing() {}
