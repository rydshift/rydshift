//! Island functions whose module has no source of its own to write their exports into: two
//! modules of one file, a module between braces inside that file, a module a macro writes, and a
//! module whose closing brace has code after it on its line. Each export reaches its own function,
//! which says which module it is in.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &raw const value;
        // SAFETY: the pointer is to a local that is alive.
        let _ = unsafe { pointer.read() };
    };
}

#[expect(
    clippy::duplicate_mod,
    reason = "the fixture holds two modules of one file, whose exports each reach their own module"
)]
#[path = "island_placed/shared.rs"]
pub mod first;
#[expect(
    clippy::duplicate_mod,
    reason = "the fixture holds two modules of one file, whose exports each reach their own module"
)]
#[path = "island_placed/shared.rs"]
pub mod second;

/// Writes a module with a function in it.
macro_rules! written {
    ($name:ident) => {
        pub mod $name {
            pub fn tripled(value: u64) -> u64 {
                set_aside!();
                value.wrapping_mul(3)
            }

            pub fn module() -> &'static str {
                set_aside!();
                module_path!()
            }
        }
    };
}

written!(by_macro);

#[rustfmt::skip]
pub mod laid_out {
    pub mod spread {
        pub fn halved(value: u64) -> u64 { set_aside!(); value / 2 }
    } pub fn after_spread() -> u64 { spread::halved(10) }
}

pub fn main() {
    println!("first: {} {}", first::counted(1), first::counted(2));
    println!("second: {} {}", second::counted(5), second::counted(5));
    println!("first again: {}", first::counted(0));
    println!("{} {}", first::module(), second::module());
    println!("{} {}", first::inner::deeper(), second::inner::deeper());
    println!("{} {}", by_macro::tripled(14), by_macro::module());
    println!(
        "{} {}",
        laid_out::spread::halved(9),
        laid_out::after_spread()
    );
}
