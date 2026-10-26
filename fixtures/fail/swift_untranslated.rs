//@ backend: swift
// What the Swift back end does not translate is an error at it.
pub async fn ready() -> u8 { //~ ERROR rydshift: the Swift back end does not translate
    1
}
