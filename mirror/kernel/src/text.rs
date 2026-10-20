//! Rust's formatting and parsing of floats and its case mapping of characters, exported for
//! the oracle that compares the runtime's against them.

use crate::output::{answer, debug, input};

/// An `f32` given by its bits, as each placeholder the oracle checks writes it.
#[unsafe(no_mangle)]
pub extern "C" fn kernel_f32_text(bits: u32) -> u32 {
    let value = f32::from_bits(bits);
    answer(format!(
        "{value} {value:?} {value:e} {value:E} {value:.0} {value:.1} {value:.3} {value:.9} {value:.2e} {value:.0e} {value:+} {value:>20} {value:<20.4} {value:020.3}"
    ))
}

/// An `f64` given by its bits, as each placeholder the oracle checks writes it.
#[unsafe(no_mangle)]
pub extern "C" fn kernel_f64_text(bits: u64) -> u32 {
    let value = f64::from_bits(bits);
    answer(format!(
        "{value} {value:?} {value:e} {value:E} {value:.0} {value:.1} {value:.3} {value:.17} {value:.2e} {value:.0e} {value:+} {value:>30} {value:<30.4} {value:030.3}"
    ))
}

/// The input read as an `f32` and as an `f64`, by their bits, or the error.
#[unsafe(no_mangle)]
pub extern "C" fn kernel_float_parse() -> u32 {
    let text = input();
    debug((
        text.parse::<f32>().map(f32::to_bits),
        text.parse::<f64>().map(f64::to_bits),
    ))
}

/// What `char::from_u32(code)` lowercases and uppercases to, its properties, how `Debug` writes
/// it, and how `escape_debug` writes it alone and twice in a string.
#[unsafe(no_mangle)]
pub extern "C" fn kernel_char_case(code: u32) -> u32 {
    match char::from_u32(code) {
        Some(character) => answer(format!(
            "{} {} {} {} {} {} {} {:?} {} {} {} {} {}",
            character.to_lowercase(),
            character.to_uppercase(),
            character.is_alphabetic(),
            character.is_numeric(),
            character.is_uppercase(),
            character.is_lowercase(),
            character.is_alphanumeric(),
            character,
            format!("A{character}Σ").to_lowercase(),
            format!("Σ{character}Σ{character}").to_lowercase(),
            format!("{character}ß").to_uppercase(),
            character.escape_debug(),
            format!("{character}{character}").escape_debug(),
        )),
        None => answer(String::from("none")),
    }
}

/// Everything the runtime's Unicode tables hold of `char::from_u32(code)`, as one line: its
/// lowercase and uppercase as code points, then whether it is alphabetic, numeric, uppercase,
/// lowercase, written escaped by `Debug`, cased for the final sigma, and skipped by it.
///
/// A capital sigma lowercases to a final sigma after a cased letter, past any letters the rule
/// skips, and before none. "cΣ" lowercases to it when `c` is cased and not skipped; "AcΣ" when
/// `c` is either.
#[unsafe(no_mangle)]
pub extern "C" fn kernel_char_properties(code: u32) -> u32 {
    let Some(character) = char::from_u32(code) else {
        return answer(String::from("none"));
    };
    let points = |text: String| {
        text.chars()
            .map(|mapped| format!("{:x}", u32::from(mapped)))
            .collect::<Vec<_>>()
            .join(",")
    };
    let final_sigma = |text: String| text.to_lowercase().ends_with('ς');
    let flags = [
        character.is_alphabetic(),
        character.is_numeric(),
        character.is_uppercase(),
        character.is_lowercase(),
        format!("{character:?}").starts_with("'\\u{"),
        final_sigma(format!("{character}Σ")),
        final_sigma(format!("A{character}Σ")),
    ];
    answer(format!(
        "{} {} {}",
        points(character.to_lowercase().to_string()),
        points(character.to_uppercase().to_string()),
        flags
            .map(|flag| if flag { '1' } else { '0' })
            .iter()
            .collect::<String>()
    ))
}
