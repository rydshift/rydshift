//! A count as a `usize`, which crosses as a framework's `Int` and panics past what either side
//! holds. The generated bindings take Swift's `Int` as `isize`, since nothing says which `Int`
//! counts, so this binding is written by hand.

use rydshift::apple::host::Platform;

use counted::Counted;

/// The binding, in a module of its own: where its field is not seen, rustc does not take a value
/// of it for one that cannot exist, and the code after one for unreachable.
mod counted {
    use rydshift::apple::host::{Absent, Platform};

    #[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSString"))]
    pub struct Counted {
        absent: Absent,
    }

    impl Counted {
        #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
        pub fn new(platform: Platform, string: &str) -> Counted {
            let _ = string;
            platform.never()
        }

        #[cfg_attr(rydshift, rydshift_tool::apple(property = "length"))]
        pub fn length(&self) -> usize {
            match self.absent {}
        }

        #[cfg_attr(rydshift, rydshift_tool::apple(method = "substring(to:)"))]
        pub fn substring_to(&self, index: usize) -> String {
            let _ = index;
            match self.absent {}
        }
    }
}

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let text = Counted::new(platform, "Hello");
    println!("{} {}", text.length(), text.substring_to(2));
}

/// A count past what Swift's `Int` holds, which no framework can be handed.
pub fn panic_case_count_past_int() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let text = Counted::new(platform, "Hello");
    println!("{}", text.substring_to(usize::MAX));
}
