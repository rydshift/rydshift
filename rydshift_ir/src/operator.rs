//! Operators.

/// What integer arithmetic does when a result does not fit.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Overflow {
    /// Panic, as a build with `overflow-checks` does.
    Checked,
    /// Wrap around, as a build without them does.
    Wrapping,
    /// Whatever the output language's own operators give (`integers = "unchecked"`): the author
    /// promises nothing overflows or divides by zero. Where the runtime computes, it wraps.
    Unchecked,
}

impl Overflow {
    /// Whether an overflow panics; where it does not, what the runtime computes wraps.
    pub const fn checks(self) -> bool {
        match self {
            Self::Checked => true,
            Self::Wrapping | Self::Unchecked => false,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    BitAnd,
    BitOr,
    BitXor,
    Shl,
    Shr,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UnaryOp {
    Not,
    Neg,
}

/// `&&` and `||`, which evaluate their right operand only when the left one does not decide.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum LogicalOp {
    And,
    Or,
}
