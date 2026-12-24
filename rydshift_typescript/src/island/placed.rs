//! A call whose answer is a mutable reference into what it lent the island to change: each
//! parameter's places lent to change are kept, in the order the island holds them, and the
//! answer is read as where it refers among them (`mirror/typescript/src/island/placed.ts`).

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::body::ElementLayout;
use rydshift_ir::island::classification::crossing::LentValues;
use rydshift_ir::island::home::{IslandExport, LentText};
use rydshift_ir::island::lent_layouts::{ElementsKept, LentLayout, LentPart, LentParts};
use rydshift_ir::island::reaching::gives_placed_values;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::runtime::RuntimeValue;
use super::super::runtime::island::IslandMember;
use super::super::{TsCodegen, index_number};
use super::wire::untyped;

/// Which references a call gives back the codecs being written find the parts of what they cross
/// for.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Placing {
    /// A mutable one, into what it was lent to change.
    changed: bool,
    /// A shared one, into what the export says the parts of lie where.
    values: bool,
}

impl Placing {
    pub(super) fn of(changed: bool, export: &IslandExport) -> Self {
        Placing {
            changed,
            values: export.lent_values == LentValues::Placed,
        }
    }
}

/// What `layout` measures, in the order the runtime reads it (`island/lent-collections.ts`).
fn measures(layout: &ElementLayout) -> Vec<u64> {
    match *layout {
        ElementLayout::Row { size, align } => vec![size, align],
        ElementLayout::Entries {
            size,
            align,
            key,
            value,
        } => vec![size, align, key, value],
        ElementLayout::Nodes {
            node,
            key,
            value,
            keys,
            values,
        } => vec![node, key, value, keys, values],
        ElementLayout::Payloads { size, first, .. } => vec![size, first],
    }
}

impl<'a> TsCodegen<'_, 'a> {
    fn place_member(&self, member: IslandMember) -> JsExpression<'a> {
        self.runtime_member(RuntimeValue::Island, member.as_str())
    }

    /// The writer of a call through `export`: one that writes what it lends with where that lies,
    /// where the function reads addresses, and that notes where it writes each shared reference
    /// the program reads the address of, where the answer may give one back (`LentValues`).
    pub(super) fn begun(&self, export: &IslandExport) -> JsExpression<'a> {
        let begun = match export.lent_text {
            LentText::GivenBack | LentText::Placed => self.js.call(
                self.place_member(IslandMember::BeginPlacing),
                [self.island_instance()],
            ),
            LentText::Copied => self.js.call(self.place_member(IslandMember::Begin), []),
        };
        match export.lent_values {
            LentValues::Copied => begun,
            LentValues::Placed => self.js.call(
                self.place_member(IslandMember::GivingLentValues),
                [
                    begun,
                    self.lent_layouts(&export.lent_layouts),
                    self.island_instance(),
                ],
            ),
        }
    }

    /// Whether the codecs being written are a call's own, which finds in what it lent where a
    /// reference it is given back is.
    pub(super) fn places_answer(&self) -> bool {
        self.placing.get() != Placing::default()
    }

    /// Whether an island function of the crate says where the shared references it gives back refer.
    fn gives_placed_values(&self) -> bool {
        gives_placed_values(self.krate.modules.iter().flat_map(|module| &module.items))
    }

    /// Whether the codecs being written find the parts of what they cross: those of such a call,
    /// and in a crate that has one whose answer may be into an allocation both sides share, every
    /// one, as the first call that shares the allocation writes its value by its own.
    fn finds_parts(&self) -> bool {
        self.places_answer() || self.gives_placed_values()
    }

    /// The name of the type the allocation of `arguments` holds, by which a reference an island
    /// gives back into it is found, where the crate has a call that gives one.
    pub(super) fn shared_kind(&self, arguments: &[Type]) -> Option<JsExpression<'a>> {
        let held = arguments.first().filter(|_| self.gives_placed_values())?;
        Some(self.js.string(&format!("{held:?}")))
    }

    /// Where the parts of what a call lends lie, `layouts`, as the runtime reads them
    /// (`island/lent-parts.ts`): each type a part is of by its position among them.
    fn lent_layouts(&self, layouts: &[LentLayout]) -> JsExpression<'a> {
        let js = &self.js;
        let at = |ty: &Type| {
            let position = layouts.iter().position(|layout| layout.ty == *ty);
            // One past them all is a type of no part a reference is to.
            js.number(index_number(position.unwrap_or(layouts.len())))
        };
        let parts = |parts: &[LentPart]| {
            js.array(
                parts
                    .iter()
                    .map(|part| js.array([js.bigint(&part.offset.to_string()), at(&part.ty)])),
            )
        };
        let kinds = js.array(
            layouts
                .iter()
                .map(|layout| js.string(&format!("{:?}", layout.ty))),
        );
        let laid = js.array(layouts.iter().map(|layout| {
            match &layout.parts {
                LentParts::Fields(fields) => js.object([("fields".to_owned(), parts(fields))]),
                LentParts::Variants(variants) => js.object([(
                    "variants".to_owned(),
                    js.object(
                        variants
                            .iter()
                            .map(|(name, fields)| (name.clone(), parts(fields))),
                    ),
                )]),
                LentParts::Elements {
                    element,
                    size,
                    align,
                    kept,
                } => js.object([
                    ("element".to_owned(), at(element)),
                    ("size".to_owned(), js.bigint(&size.to_string())),
                    ("align".to_owned(), js.bigint(&align.to_string())),
                    ("apart".to_owned(), js.bool(*kept == ElementsKept::Apart)),
                ]),
                LentParts::Boxed(held) => js.object([("boxed".to_owned(), at(held))]),
                LentParts::Collection { held, layout } => js.object([
                    ("held".to_owned(), js.array(held.iter().map(&at))),
                    (
                        "measures".to_owned(),
                        js.array(
                            measures(layout)
                                .into_iter()
                                .map(|bytes| js.bigint(&bytes.to_string())),
                        ),
                    ),
                ]),
            }
        }));
        js.object([("kinds".to_owned(), kinds), ("layouts".to_owned(), laid)])
    }

    /// The statements that keep the places a parameter of type `ty`, bound to `name`, lent to
    /// change once it is written to `call`, under a name they return: a mutable reference lends
    /// what it refers to last, after what is inside it.
    pub(super) fn kept_places(
        &self,
        call: &str,
        ty: &Type,
        name: &str,
        span: SpanId,
        body: &mut Vec<Statement<'a>>,
    ) -> String {
        if let Type::Reference {
            mutable: true,
            pointee,
        } = ty
            && !self.stays_in_island(pointee)
            && !matches!(**pointee, Type::Std(StdType::Formatter, _))
        {
            let holding = match &**pointee {
                Type::Slice(_) => "slice",
                _ if self.reference_is_boxed(pointee) => "place",
                Type::Std(StdType::Vec, _) => "vec",
                _ => "object",
            };
            body.push(self.js.expr_stmt(self.js.call(
                self.place_member(IslandMember::LentPlace),
                [
                    self.js.ident(call),
                    self.js.ident(name),
                    self.js.string(holding),
                    self.wire(pointee, span),
                ],
            )));
        }
        self.taken_places(call, body)
    }

    /// The statement that takes the places lent to change of the parameter just written to
    /// `call`, under the name it returns.
    pub(super) fn taken_places(&self, call: &str, body: &mut Vec<Statement<'a>>) -> String {
        let places = self.names.borrow_mut().fresh("lent");
        body.push(self.js.let_decl(
            &places,
            None,
            Some(self.js.call(
                self.place_member(IslandMember::LentPlaces),
                [self.js.ident(call)],
            )),
            true,
        ));
        places
    }

    /// The codec of the answer that is a mutable reference to `pointee`, found in the places the
    /// call's parameters lent to change, where those are being read: as the object the program
    /// holds the reference as, the place it holds, the elements of a slice or text.
    pub(super) fn placed_wire(&self, pointee: &Type) -> Option<JsExpression<'a>> {
        let lent = self.answer_lent.borrow().clone()?;
        self.codec_scoped.set(true);
        let holding = match pointee {
            Type::Slice(_) => "elements",
            Type::Str => "text",
            _ if self.reference_is_boxed(pointee) => "place",
            _ => "object",
        };
        Some(self.js.call(
            self.place_member(IslandMember::Placed),
            [self.js.ident(&lent), self.js.string(holding)],
        ))
    }

    /// The codec of a shared reference to `pointee` by `borrowed`, that of what it refers to: an
    /// answer that says where its references refer does so of each one to a sized value, whether
    /// or not the crate reads its address.
    pub(super) fn referring_wire(
        &self,
        borrowed: JsExpression<'a>,
        pointee: &Type,
    ) -> JsExpression<'a> {
        match pointee {
            // Each says where it lies itself.
            Type::Str | Type::TraitObject(_) => borrowed,
            Type::Slice(_) if self.placing.get().values => self.js.call(
                self.island_member(IslandMember::LentRun),
                [borrowed, self.js.string(&format!("{pointee:?}"))],
            ),
            Type::Slice(_) => borrowed,
            Type::Unit | Type::Parameter(_) | Type::Projection { .. } => self
                .js
                .call(self.island_member(IslandMember::Passed), [borrowed]),
            _ if self.held_by_value(pointee) => self
                .js
                .call(self.island_member(IslandMember::Passed), [borrowed]),
            _ => self.js.call(
                self.island_member(IslandMember::Referred),
                [borrowed, self.js.string(&format!("{pointee:?}"))],
            ),
        }
    }

    /// How the part at a position of a struct's, a tuple's or an enum's value is found, where the
    /// codecs being written find them: each field by its key and its codec, in the order they
    /// cross, of the variant the value is for an enum.
    pub(super) fn record_part(
        &self,
        variants: impl FnOnce() -> Vec<(Option<String>, Vec<(String, JsExpression<'a>)>)>,
    ) -> Option<JsExpression<'a>> {
        if !self.finds_parts() {
            return None;
        }
        let variants = variants();
        let place = self.names.borrow_mut().fresh("place");
        let index = self.names.borrow_mut().fresh("index");
        let fields = |fields: Vec<(String, JsExpression<'a>)>| {
            self.js.array(fields.into_iter().map(|(key, codec)| {
                self.js
                    .array([self.js.string(&key), self.js.arrow_expr(Vec::new(), codec)])
            }))
        };
        let (member, listed) = match variants.as_slice() {
            [(None, _)] => (
                IslandMember::FieldPart,
                fields(
                    variants
                        .into_iter()
                        .flat_map(|(_, fields)| fields)
                        .collect(),
                ),
            ),
            _ => (
                IslandMember::VariantPart,
                self.js.object(
                    variants
                        .into_iter()
                        .map(|(name, listed)| (name.unwrap_or_default(), fields(listed))),
                ),
            ),
        };
        Some(self.js.arrow_expr(
            vec![untyped(&place), untyped(&index)],
            self.js.call(
                self.place_member(member),
                [self.js.ident(&place), self.js.ident(&index), listed],
            ),
        ))
    }
}
