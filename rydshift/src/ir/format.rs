//! `format_args!` templates.

/// One `{...}` placeholder.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub struct Placeholder {
    pub argument: usize,
    pub fill: char,
    pub align: Option<Align>,
    pub sign_plus: bool,
    pub sign_minus: bool,
    pub alternate: bool,
    pub zero_pad: bool,
    pub debug_hex: Option<DebugHex>,
    pub width: Option<Count>,
    pub precision: Option<Count>,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    Left,
    Right,
    Center,
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum DebugHex {
    Lower,
    Upper,
}

/// A width or precision: a literal, or taken from another argument.
#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Count {
    Literal(u16),
    Argument(u16),
}

#[derive(serde::Serialize, serde::Deserialize, Debug, Clone, PartialEq, Eq)]
pub enum Piece {
    Literal(String),
    Placeholder(Placeholder),
}
