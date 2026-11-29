//! Island functions wherever a module can declare one, and however one can be declared.
//! The export of each is written into the module that declares it.

mod inner {
    pub fn width() -> u32 {
        std::mem::size_of::<u64>() as u32
    }

    pub mod deeper {
        pub fn width() -> u32 {
            std::mem::size_of::<u16>() as u32
        }

        fn hidden() -> u32 {
            std::mem::align_of::<u32>() as u32
        }

        /// Translated, and reaches an island function nothing outside the module can name.
        pub fn shown() -> u32 {
            hidden() * 10
        }
    }
} // the brace before this comment closes `inner`

mod sibling {
    pub fn width() -> u32 {
        std::mem::size_of::<[u8; 12]>() as u32
    }
}

// Kept on one line: the export is written before a brace that shares its line.
#[rustfmt::skip]
mod of_one_line { pub fn width() -> u32 { std::mem::size_of::<u8>() as u32 } }

/// Declares an island function.
macro_rules! measured {
    ($name:ident, $measured:ty) => {
        fn $name() -> u32 {
            std::mem::size_of::<$measured>() as u32
        }
    };
}

measured!(from_a_macro, [u16; 5]);

fn around_a_function() -> u32 {
    fn within() -> u32 {
        std::mem::size_of::<u32>() as u32
    }
    within() + 100
}

fn around_a_type(scale: u32) -> u32 {
    struct Within(u32);
    impl Within {
        fn measured(&self) -> u32 {
            self.0 * std::mem::size_of::<u16>() as u32
        }
    }
    Within(scale).measured()
}

fn around_a_closure(scale: u32) -> u32 {
    let measure = || std::mem::align_of::<u16>() as u32;
    measure() * scale
}

/// # Safety
///
/// Always safe: the marker is what is exercised.
pub unsafe fn unchecked(value: u32) -> u32 {
    value + std::mem::size_of::<u8>() as u32
}

fn r#loop(r#type: u32) -> u32 {
    r#type + std::mem::size_of::<u16>() as u32
}

pub fn exported(value: i32, flag: bool) -> i32 {
    if flag {
        value - std::mem::size_of::<i32>() as i32
    } else {
        value
    }
}

extern "C" fn with_the_c_convention(value: u32) -> u32 {
    value * std::mem::align_of::<u64>() as u32
}

#[inline(never)]
#[cold]
#[must_use]
fn with_attributes() -> u32 {
    std::mem::size_of::<i64>() as u32
}

const fn constant(value: u32) -> u32 {
    value + std::mem::size_of::<u32>() as u32
}

pub fn main() {
    println!(
        "modules: {} {} {} {}",
        inner::width(),
        inner::deeper::width(),
        sibling::width(),
        of_one_line::width()
    );
    println!(
        "hidden behind a translated function: {}",
        inner::deeper::shown()
    );
    println!("from a macro: {}", from_a_macro());
    println!(
        "around: {} {} {}",
        around_a_function(),
        around_a_closure(21),
        around_a_type(9)
    );
    // SAFETY: the function is safe to call with any value.
    println!("unsafe: {}", unsafe { unchecked(41) });
    println!("raw names: {}", r#loop(40));
    println!("exported: {} {}", exported(46, true), exported(46, false));
    println!("c convention: {}", with_the_c_convention(5));
    println!("attributes: {}", with_attributes());
    println!("const function: {}", constant(38));
}
