//! Where a part of a temporary a borrow is made of lies: at its offset in where the whole does, in
//! the constant rustc promotes it to or in the slot it gives it (`rydshift_ir::places`).

use rydshift_ir::expression::Expression;
use rydshift_ir::places::temporary_root;

use super::super::Lowering;
use super::super::within::Within;
use super::raw;
use crate::swift::Expression as SwiftExpression;

impl<'ir> Lowering<'ir, '_> {
    /// Where `place`, a part of a temporary the borrow `borrow` is made of, lies, `within` the
    /// temporary: `None` where it is no part of one, or Swift cannot name where it lies.
    pub(super) fn temporary_part_address(
        &self,
        borrow: &'ir Expression,
        place: &'ir Expression,
        within: Option<Within>,
    ) -> Option<SwiftExpression> {
        let whole = temporary_root(place)?;
        let lying = self.borrowed_address(borrow, whole, within)?;
        Some(raw("at").call(vec![lying, self.within_offset(within?)?]))
    }
}
