//! The value whose variant a pattern tests, kept in a local where the place it is read from is one
//! TypeScript does not narrow: what a call gives, such as an element of a slice or the payload of
//! an option of an option. Its fields are then those of the variant.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::pattern::Pattern;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::place::PatternPlace;

impl<'a> TsCodegen<'_, 'a> {
    /// The place to match the variant of the value of `ty` at `place` in, whose fields are matched
    /// against `fields`: `place` itself, or a local `conditions` keeps the value in.
    pub(super) fn held_variant(
        &self,
        place: &PatternPlace,
        ty: &Type,
        fields: &[(usize, Pattern)],
        conditions: &mut Vec<JsExpression<'a>>,
    ) -> PatternPlace {
        let reads_fields = fields
            .iter()
            .any(|(_, pattern)| !matches!(pattern, Pattern::Wildcard));
        if !reads_fields || place.narrows() {
            return place.clone();
        }
        let held = self.temp("held");
        self.push(
            self.js
                .let_decl(&held, Some(self.compile_type(ty)), None, false),
        );
        conditions.push(
            self.js.sequence([
                self.js
                    .assign(self.js.target_ident(&held), place.read(self)),
                self.js.bool(true),
            ]),
        );
        PatternPlace::Local(held)
    }
}
