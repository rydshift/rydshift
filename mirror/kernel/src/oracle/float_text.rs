//! How each placeholder the oracles check writes a float: the kernel's export and the native
//! oracle the Swift runtime replays write the same text.

/// An `f32`, as each placeholder writes it.
pub fn f32_text(value: f32) -> String {
    format!(
        "{value} {value:?} {value:e} {value:E} {value:.0} {value:.1} {value:.3} {value:.9} {value:.2e} {value:.0e} {value:+} {value:>20} {value:<20.4} {value:020.3}"
    )
}

/// An `f64`, as each placeholder writes it.
pub fn f64_text(value: f64) -> String {
    format!(
        "{value} {value:?} {value:e} {value:E} {value:.0} {value:.1} {value:.3} {value:.17} {value:.2e} {value:.0e} {value:+} {value:>30} {value:<30.4} {value:030.3}"
    )
}
