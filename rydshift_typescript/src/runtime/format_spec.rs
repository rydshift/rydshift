//! Property names and fixed values in the runtime's format placeholder schema.

use rydshift_ir::format::Align;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FormatField {
    Arg,
    Fill,
    Align,
    Sign,
    Alternate,
    ZeroPad,
    Width,
    Precision,
    DebugHex,
}

impl FormatField {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Arg => "arg",
            Self::Fill => "fill",
            Self::Align => "align",
            Self::Sign => "sign",
            Self::Alternate => "alternate",
            Self::ZeroPad => "zeroPad",
            Self::Width => "width",
            Self::Precision => "precision",
            Self::DebugHex => "debugHex",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FormatValue {
    Left,
    Right,
    Center,
    Lower,
    Upper,
    Plus,
    Minus,
}

impl FormatValue {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Right => "right",
            Self::Center => "center",
            Self::Lower => "lower",
            Self::Upper => "upper",
            Self::Plus => "+",
            Self::Minus => "-",
        }
    }
}

/// A variant of `fmt::Alignment`, which the runtime holds as its name.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AlignmentName {
    Left,
    Right,
    Center,
}

impl AlignmentName {
    pub const fn of(align: Align) -> Self {
        match align {
            Align::Left => Self::Left,
            Align::Right => Self::Right,
            Align::Center => Self::Center,
        }
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Left => "Left",
            Self::Right => "Right",
            Self::Center => "Center",
        }
    }
}
