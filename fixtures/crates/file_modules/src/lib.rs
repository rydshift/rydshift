//! Modules in files of their own, one inside another, and a module written inline.

pub mod shapes;

pub mod inline {
    pub fn unit() -> u32 {
        1
    }
}

pub fn total() -> u32 {
    shapes::circle::radius() + inline::unit()
}
