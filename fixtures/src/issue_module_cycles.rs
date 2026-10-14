//! Modules that name each other, and whose constants are made of each other's: Rust has no
//! order of loading, so each is whole wherever the other reaches it.

pub mod first {
    pub const BASE: u32 = 7;
    pub const DOUBLED: u32 = super::second::OFFSET * 2;

    pub fn describe() -> String {
        format!(
            "first {} {} {}",
            BASE,
            DOUBLED,
            super::second::describe_short()
        )
    }
}

pub mod second {
    pub const OFFSET: u32 = super::first::BASE + 1;
    pub static TABLE: [u32; 3] = [super::first::BASE, OFFSET, super::first::DOUBLED];

    pub fn describe_short() -> String {
        format!("second {OFFSET}")
    }

    pub fn total() -> u32 {
        TABLE.iter().sum()
    }
}

pub fn main() {
    println!("{}", first::describe());
    println!("{:?} {}", second::TABLE, second::total());
}
