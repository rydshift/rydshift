//! Operators.

/// What integer arithmetic does when a result does not fit.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Overflow {
    /// Panic, as a build with `overflow-checks` does.
    Checked,
    /// Wrap around, as a build without them does.
    Wrapping,
}

/// What integer arithmetic does on overflow in a crate: what its `overflow-checks` setting
/// says, or `integers` in `[translation]`, and the items whose translation decides otherwise.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Overflows {
    pub crate_wide: Overflow,
    /// Each item that differs, by its symbol, in the symbols' order.
    items: Vec<(super::symbol::SymbolId, Overflow)>,
}

impl Overflows {
    pub fn new(
        crate_wide: Overflow,
        items: impl IntoIterator<Item = (super::symbol::SymbolId, Overflow)>,
    ) -> Overflows {
        let mut items: Vec<_> = items.into_iter().collect();
        items.sort_by_key(|(symbol, _)| *symbol);
        Overflows { crate_wide, items }
    }

    /// What it does in `item`, or outside any item.
    pub fn at(&self, item: Option<super::symbol::SymbolId>) -> Overflow {
        item.and_then(|item| {
            self.items
                .binary_search_by_key(&item, |(symbol, _)| *symbol)
                .ok()
                .and_then(|index| self.items.get(index))
        })
        .map_or(self.crate_wide, |(_, overflow)| *overflow)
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
