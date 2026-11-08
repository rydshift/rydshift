//! Island exports can be injected beside constants, macro-written modules, crowded modules and
//! tracked functions.

pub const WIDTH: u32 = {
    const fn in_a_constant() -> u32 {
        std::mem::size_of::<u32>() as u32
    }
    in_a_constant()
};

macro_rules! module {
    ($name:ident) => {
        pub mod $name {
            pub fn in_a_module_from_a_macro() -> u32 {
                std::mem::size_of::<u16>() as u32
            }
        }
    };
}

module!(expanded);

#[rustfmt::skip]
pub mod crowded { pub fn before_more_code() -> u32 { std::mem::size_of::<u8>() as u32 } }
pub fn after() {}

#[track_caller]
pub fn asks_for_its_caller() -> u32 {
    std::panic::Location::caller().line() + std::mem::size_of::<u32>() as u32
}

pub fn main() {
    println!(
        "{} {} {}",
        WIDTH,
        expanded::in_a_module_from_a_macro(),
        crowded::before_more_code()
    );
    println!("{}", asks_for_its_caller());
    after();
}
