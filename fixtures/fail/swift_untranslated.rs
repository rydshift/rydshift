//@ backend: swift
// What the Swift back end does not translate is an error at it.
pub fn second() -> std::time::Duration { //~ ERROR rydshift: the Swift back end does not translate
    std::time::Duration::from_secs(1)
}

pub struct Noisy;

impl Drop for Noisy {
    fn drop(&mut self) {}
}

pub fn handed(pinned: std::pin::Pin<&mut Noisy>) {
    let _ = pinned;
}

pub fn pinned_argument() {
    handed(std::pin::pin!(Noisy)); //~ ERROR rydshift: the Swift back end does not translate a `super let` of a value with a destructor that a temporary's scope drops
}
