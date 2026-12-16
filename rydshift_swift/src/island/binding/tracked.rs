//! The binding of an island function that tracks its caller.

use rydshift_ir::item::Function;

use super::island_member;
use crate::SwiftCodegen;
use crate::body::locations::CALLER;
use crate::items::Member;
use crate::items::signature::caller_param;
use crate::runtime::island::IslandMember;
use crate::runtime::thrown::panics;
use crate::swift::{Declaration, Expression, Statement};

impl SwiftCodegen<'_> {
    /// `binding`, of `function`, a member of `member`, as it is where `function` tracks its
    /// caller: it takes where it is called, as such a function does, and runs its call through
    /// `Island.tracked`, which a panic the island locates at its call of the function began at.
    pub(crate) fn tracked_binding(
        &self,
        function: &Function,
        member: Member<'_>,
        binding: Declaration,
    ) -> Option<Declaration> {
        let Declaration::Function(mut declared) = binding else {
            return Some(binding);
        };
        if !function.caller.tracks() {
            return Some(Declaration::Function(declared));
        }
        let Some(body) = declared.body.take() else {
            return Some(Declaration::Function(declared));
        };
        declared.params.push(caller_param(member));
        let call = Expression::Closure {
            params: Vec::new(),
            throws: Some(panics()),
            output: declared.output.clone(),
            body,
        };
        let tracked = island_member(IslandMember::Tracked)
            .call(vec![self.island_entries(), Expression::name(CALLER), call])
            .tried();
        declared.body = Some(vec![Statement::Return(Some(tracked))]);
        Some(Declaration::Function(declared))
    }
}
