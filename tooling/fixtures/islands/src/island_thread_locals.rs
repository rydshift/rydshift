//! `thread_local!` values with destructors made on the main thread by island code and by code
//! that is translated otherwise, in turn: the thread drops them in one list, the last made
//! first, once the entry has returned.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// A value that says when it is dropped.
struct Noisy(&'static str);

impl Drop for Noisy {
    fn drop(&mut self) {
        println!("drop {}", self.0);
    }
}

thread_local! {
    #[expect(clippy::missing_const_for_thread_local, reason = "the fixture holds a value made the first time the thread reads it")]
    static FIRST: Noisy = Noisy("first");
    #[expect(clippy::missing_const_for_thread_local, reason = "the fixture holds a value made the first time the thread reads it")]
    static SECOND: Noisy = Noisy("second");
    #[expect(clippy::missing_const_for_thread_local, reason = "the fixture holds a value made the first time the thread reads it")]
    static THIRD: Noisy = Noisy("third");
}

fn made_in_the_island() {
    set_aside!();
    SECOND.with(|second| println!("made {}", second.0));
}

pub fn main() {
    FIRST.with(|first| println!("made {}", first.0));
    made_in_the_island();
    THIRD.with(|third| println!("made {}", third.0));
}
