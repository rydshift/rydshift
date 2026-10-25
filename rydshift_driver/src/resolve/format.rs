//! Decoding of `format_args!` templates.
//!
//! rustc lowers `format_args!` to `fmt::Arguments::new(template, &[args])`, where `template` is
//! the byte encoding documented on `core::fmt::Arguments`: length-prefixed literal pieces,
//! placeholder records, and a terminating zero.

use rydshift_ir::format::{Align, Count, DebugHex, Piece, Placeholder};

const SIGN_PLUS: u32 = 1 << 21;
const SIGN_MINUS: u32 = 1 << 22;
const ALTERNATE: u32 = 1 << 23;
const ZERO_PAD: u32 = 1 << 24;
const DEBUG_LOWER_HEX: u32 = 1 << 25;
const DEBUG_UPPER_HEX: u32 = 1 << 26;

/// A count of a placeholder. Its flag says the placeholder has one; the template holds its value
/// only when the value is an argument or not zero.
#[derive(Clone, Copy)]
enum CountField {
    Width,
    Precision,
}

impl CountField {
    const fn flag(self) -> u32 {
        match self {
            Self::Width => 1 << 27,
            Self::Precision => 1 << 28,
        }
    }

    /// The bit of the placeholder's head that says its value follows.
    const fn encoded(self) -> u8 {
        match self {
            Self::Width => 1 << 1,
            Self::Precision => 1 << 2,
        }
    }

    /// The bit of the placeholder's head that says its value is an argument's index.
    const fn indirect(self) -> u8 {
        match self {
            Self::Width => 1 << 4,
            Self::Precision => 1 << 5,
        }
    }
}
const DEFAULT_FLAGS: u32 = ' ' as u32 | (3 << 29);

/// Decodes a template. `None` means the bytes are not a valid template for this toolchain.
pub fn decode(template: &[u8]) -> Option<Vec<Piece>> {
    let mut pieces = Vec::new();
    let mut position = 0usize;
    let mut next_argument = 0usize;
    loop {
        let head = *template.get(position)?;
        position = position.checked_add(1)?;
        match head {
            0 => return Some(pieces),
            0x80 => {
                let length = usize::from(read_u16(template, position)?);
                position = position.checked_add(2)?;
                let text =
                    std::str::from_utf8(template.get(position..position.checked_add(length)?)?)
                        .ok()?;
                pieces.push(Piece::Literal(text.to_string()));
                position = position.checked_add(length)?;
            }
            length @ 1..=0x7f => {
                let length = usize::from(length);
                let text =
                    std::str::from_utf8(template.get(position..position.checked_add(length)?)?)
                        .ok()?;
                pieces.push(Piece::Literal(text.to_string()));
                position = position.checked_add(length)?;
            }
            placeholder if placeholder & 0xc0 == 0xc0 => {
                let flags = if placeholder & 1 != 0 {
                    let value = read_u32(template, position)?;
                    position = position.checked_add(4)?;
                    value
                } else {
                    DEFAULT_FLAGS
                };
                let width = count(
                    CountField::Width,
                    flags,
                    placeholder,
                    template,
                    &mut position,
                )?;
                let precision = count(
                    CountField::Precision,
                    flags,
                    placeholder,
                    template,
                    &mut position,
                )?;
                let argument = if placeholder & 8 != 0 {
                    let value = usize::from(read_u16(template, position)?);
                    position = position.checked_add(2)?;
                    value
                } else {
                    next_argument
                };
                next_argument = argument.checked_add(1)?;
                pieces.push(Piece::Placeholder(Placeholder {
                    argument,
                    fill: char::from_u32(flags & 0x1f_ffff)?,
                    align: match (flags >> 29) & 3 {
                        0 => Some(Align::Left),
                        1 => Some(Align::Right),
                        2 => Some(Align::Center),
                        _ => None,
                    },
                    sign_plus: flags & SIGN_PLUS != 0,
                    sign_minus: flags & SIGN_MINUS != 0,
                    alternate: flags & ALTERNATE != 0,
                    zero_pad: flags & ZERO_PAD != 0,
                    debug_hex: if flags & DEBUG_LOWER_HEX != 0 {
                        Some(DebugHex::Lower)
                    } else if flags & DEBUG_UPPER_HEX != 0 {
                        Some(DebugHex::Upper)
                    } else {
                        None
                    },
                    width,
                    precision,
                }));
            }
            _ => return None,
        }
    }
}

/// The `field` of the placeholder with `flags` whose head is `placeholder`: absent, zero when
/// the template leaves its value out, or the value that follows.
fn count(
    field: CountField,
    flags: u32,
    placeholder: u8,
    template: &[u8],
    position: &mut usize,
) -> Option<Option<Count>> {
    if placeholder & field.encoded() == 0 {
        return Some((flags & field.flag() != 0).then_some(Count::Literal(0)));
    }
    let value = read_u16(template, *position)?;
    *position = position.checked_add(2)?;
    Some(Some(if placeholder & field.indirect() != 0 {
        Count::Argument(value)
    } else {
        Count::Literal(value)
    }))
}

fn read_u16(bytes: &[u8], position: usize) -> Option<u16> {
    let slice = bytes.get(position..position.checked_add(2)?)?;
    Some(u16::from_le_bytes([*slice.first()?, *slice.get(1)?]))
}

fn read_u32(bytes: &[u8], position: usize) -> Option<u32> {
    let slice = bytes.get(position..position.checked_add(4)?)?;
    Some(u32::from_le_bytes([
        *slice.first()?,
        *slice.get(1)?,
        *slice.get(2)?,
        *slice.get(3)?,
    ]))
}

#[cfg(test)]
mod tests {
    use super::{Align, Count, Piece, decode};

    #[test]
    fn decodes_literal_and_default_placeholder() {
        let pieces = decode(b"\x06hello \xC0\x01\n\x00");
        let Some(pieces) = pieces else {
            panic!("template did not decode")
        };
        assert_eq!(pieces.len(), 3);
        assert_eq!(pieces.first(), Some(&Piece::Literal("hello ".to_string())));
        assert!(
            matches!(pieces.get(1), Some(Piece::Placeholder(placeholder)) if placeholder.argument == 0 && placeholder.align.is_none())
        );
    }

    #[test]
    fn decodes_width_and_alignment() {
        // `{:>5}`: flags present (right align, space fill) and width 5.
        let flags: u32 = ' ' as u32 | (1 << 29);
        let mut template = vec![0xC3];
        template.extend_from_slice(&flags.to_le_bytes());
        template.extend_from_slice(&5u16.to_le_bytes());
        template.push(0);
        let Some(pieces) = decode(&template) else {
            panic!("template did not decode")
        };
        let Some(Piece::Placeholder(placeholder)) = pieces.first() else {
            panic!("no placeholder")
        };
        assert_eq!(placeholder.align, Some(Align::Right));
        assert_eq!(placeholder.width, Some(Count::Literal(5)));
    }

    #[test]
    fn decodes_a_zero_precision_the_template_leaves_out() {
        // `{:.0}`: the flags say there is a precision, and its value, zero, is not written.
        let flags: u32 = ' ' as u32 | (1 << 28) | (3 << 29);
        let mut template = vec![0xC1];
        template.extend_from_slice(&flags.to_le_bytes());
        template.push(0);
        let Some(pieces) = decode(&template) else {
            panic!("template did not decode")
        };
        let Some(Piece::Placeholder(placeholder)) = pieces.first() else {
            panic!("no placeholder")
        };
        assert_eq!(placeholder.precision, Some(Count::Literal(0)));
        assert_eq!(placeholder.width, None);
    }

    #[test]
    fn rejects_truncated_template() {
        assert!(decode(b"\x06hel").is_none());
    }
}
