//! Operator trait calls that remain calls in THIR, and the conversions that are views.

use super::StdTrait;
use crate::operator::{BinaryOp, UnaryOp};

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum OpsFunction {
    /// The method of an operator trait: `Add::add`, `BitAnd::bitand`.
    Binary(BinaryOp),
    /// The method of a compound assignment trait: `AddAssign::add_assign`.
    Assign(BinaryOp),
    /// `Neg::neg` or `Not::not`.
    Unary(UnaryOp),
    Index,
    IndexMut,
    DerefMut,
    /// A view of a value: `AsRef::as_ref`, `AsMut::as_mut`, `Borrow::borrow`,
    /// `BorrowMut::borrow_mut`.
    AsRef,
}

/// The name of the method of the trait that overloads `op`. A comparison has no trait of its
/// own here.
const fn operator_method(op: BinaryOp) -> Option<&'static str> {
    Some(match op {
        BinaryOp::Add => "add",
        BinaryOp::Sub => "sub",
        BinaryOp::Mul => "mul",
        BinaryOp::Div => "div",
        BinaryOp::Rem => "rem",
        BinaryOp::BitAnd => "bitand",
        BinaryOp::BitOr => "bitor",
        BinaryOp::BitXor => "bitxor",
        BinaryOp::Shl => "shl",
        BinaryOp::Shr => "shr",
        BinaryOp::Eq | BinaryOp::Ne | BinaryOp::Lt | BinaryOp::Le | BinaryOp::Gt | BinaryOp::Ge => {
            return None;
        }
    })
}

impl OpsFunction {
    pub fn parse(path: &str) -> Option<Self> {
        // An operator trait has one method, named after the trait.
        if let Some((owner, method)) = path.rsplit_once("::") {
            let operator = StdTrait::parse(owner);
            if let Some(StdTrait::Binary(op)) = operator
                && operator_method(op) == Some(method)
            {
                return Some(Self::Binary(op));
            }
            if let Some(StdTrait::Assign(op)) = operator
                && operator_method(op)
                    .is_some_and(|name| method.strip_suffix("_assign") == Some(name))
            {
                return Some(Self::Assign(op));
            }
            if let Some(StdTrait::Unary(op)) = operator {
                let name = match op {
                    UnaryOp::Neg => "neg",
                    UnaryOp::Not => "not",
                };
                if method == name {
                    return Some(Self::Unary(op));
                }
            }
        }
        Some(match path {
            "core::ops::index::Index::index" => Self::Index,
            "core::ops::index::IndexMut::index_mut" => Self::IndexMut,
            "core::ops::deref::DerefMut::deref_mut" => Self::DerefMut,
            "core::convert::AsRef::as_ref"
            | "core::convert::AsMut::as_mut"
            | "core::borrow::Borrow::borrow"
            | "core::borrow::BorrowMut::borrow_mut" => Self::AsRef,
            _ => return None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::OpsFunction;
    use crate::operator::BinaryOp;

    #[test]
    fn parses_operator_functions() {
        assert_eq!(
            OpsFunction::parse("core::ops::arith::Mul::mul"),
            Some(OpsFunction::Binary(BinaryOp::Mul))
        );
        assert_eq!(
            OpsFunction::parse("core::ops::bit::ShlAssign::shl_assign"),
            Some(OpsFunction::Assign(BinaryOp::Shl))
        );
        assert_eq!(OpsFunction::parse("core::ops::arith::Mul::unknown"), None);
    }
}
