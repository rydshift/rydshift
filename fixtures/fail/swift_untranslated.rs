//@ backend: swift
// What the Swift back end does not translate is an error at it.
pub fn second() -> std::time::Duration { //~ ERROR rydshift: the Swift back end does not translate
    std::time::Duration::from_secs(1)
}
