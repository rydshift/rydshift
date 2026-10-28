//! A class configured through its properties: raw values of enumerations handed over and read
//! back, and an optional structure.

use rydshift::apple::foundation::{
    Locale, NsNumber, NumberFormatter, NumberFormatterRoundingMode, NumberFormatterStyle,
};
use rydshift::apple::host::Platform;

pub fn main() {
    let Some(platform) = Platform::detect() else {
        return;
    };
    let formatter = NumberFormatter::new(platform);
    let locale = Locale::with_identifier(platform, "en_US");
    println!("{}", locale.identifier());
    formatter.set_locale(Some(&locale));
    formatter.set_number_style(NumberFormatterStyle::SPELL_OUT);
    println!(
        "{:?}",
        formatter.string(&NsNumber::with_value_isize(platform, 42))
    );
    formatter.set_number_style(NumberFormatterStyle::DECIMAL);
    formatter.set_rounding_mode(NumberFormatterRoundingMode::HALF_UP);
    formatter.set_maximum_fraction_digits(0);
    println!(
        "{:?}",
        formatter.string(&NsNumber::with_value_f64(platform, 2.5))
    );
    println!("{:?}", formatter.number_style());
    println!("{:?}", formatter.locale().map(|locale| locale.identifier()));
}
