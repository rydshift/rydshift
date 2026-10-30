//@ backend: swift
// What the Swift back end does not translate is an error at it.
pub fn mutex() -> std::sync::Mutex<i32> { //~ ERROR rydshift: the Swift back end does not translate
    std::sync::Mutex::new(1)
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
