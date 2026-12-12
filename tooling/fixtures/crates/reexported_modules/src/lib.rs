//! A module re-exported at a path of its own, with the one inside it, and a module of nothing but
//! macros, which has a file as every module does.

mod declared {
    pub mod shapes {
        pub mod circle {
            pub fn radius() -> u32 {
                3
            }
        }
    }
}

pub mod quiet {
    #[macro_export]
    macro_rules! quieted {
        () => {};
    }
}

pub mod prelude {
    pub use crate::declared::shapes as forms;
    pub use crate::quiet as silent;
}
