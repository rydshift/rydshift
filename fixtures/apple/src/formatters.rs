//! Cases of an enum of Swift's handed over and read back, and a raw value of one.

use rydshift::apple::host::Platform;

use crate::foundation::{Locale, NsNumber, NumberFormatter, RoundingMode, Style};

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let formatter = NumberFormatter::new(platform);
    let locale = Locale::new(platform, "en_US");
    println!("{}", locale.identifier());
    formatter.set_locale(&locale);
    formatter.set_number_style(Style::SpellOut);
    println!("{:?}", formatter.string_from(&NsNumber::new(platform, 42)));
    formatter.set_number_style(Style::Decimal);
    formatter.set_rounding_mode(RoundingMode::HALF_UP);
    formatter.set_maximum_fraction_digits(0);
    println!(
        "{:?}",
        formatter.string_from(&NsNumber::of_float(platform, 2.5))
    );
    println!("{:?}", formatter.number_style());
}

/// A fresh formatter's style is `none`, which the Rust enum has no variant of.
pub fn panic_case_style_without_variant() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    println!("{:?}", NumberFormatter::new(platform).number_style());
}
