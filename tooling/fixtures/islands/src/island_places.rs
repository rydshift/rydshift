//! Island exports can be injected beside constants, macro-written modules, crowded modules and
//! tracked functions, and named for a method of an impl inside a constant, as a derive writes one.

/// Reads through a raw pointer, which sets the function around it aside.
macro_rules! set_aside {
    () => {
        let value = 0_u8;
        let pointer = &value as *const u8;
        let _ = unsafe { pointer.read() };
    };
}

/// A trait an impl inside a constant meets.
pub trait Measured {
    fn measured(&self) -> u32;
}

/// A length its impl of `Measured` and its own impl, declared inside a constant, read in the
/// island.
pub struct Ruler(u32);

const _: () = {
    impl Measured for Ruler {
        fn measured(&self) -> u32 {
            set_aside!();
            self.0.wrapping_mul(3)
        }
    }

    impl Ruler {
        pub fn halved(&self) -> u32 {
            set_aside!();
            self.0 / 2
        }
    }
};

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
    println!("measured {} {}", Ruler(14).measured(), Ruler(14).halved());
    after();
}
