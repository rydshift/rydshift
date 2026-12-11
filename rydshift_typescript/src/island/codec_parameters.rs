//! The message codecs a generic item is handed (`Layouts::codecs`): one parameter for each type
//! parameter, or projection of one, that the messages of a worker it spawns, or of what it calls,
//! name, and what each call of it hands for them (`Layouts::codec_sites`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Call;
use rydshift_ir::layout::{CodecArgument, HandedCodec, IdentityEntry, LayoutSite};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::names::Positional;
use super::super::runtime::island::IslandMember;
use super::super::runtime::types::RuntimeType;

/// The member of a `MessageCodec` that holds the record of each trait it holds one of.
const RECORD_MEMBERS: [(StdTrait, &str); 5] = [
    (StdTrait::Hash, "hash"),
    (StdTrait::PartialEq, "eq"),
    (StdTrait::Ord, "ord"),
    (StdTrait::PartialOrd, "partialOrd"),
    (StdTrait::BuildHasher, "build"),
];

impl<'a> TsCodegen<'_, 'a> {
    /// The codec parameters of `symbol`, bound for the body that follows.
    pub(crate) fn bind_codecs(&self, symbol: SymbolId) -> Vec<JsParam<'a>> {
        self.parameter_codecs.borrow_mut().clear();
        let layouts = self.krate.layouts_of(symbol.krate);
        *self.tabled_codecs.borrow_mut() = layouts
            .map(|layouts| layouts.tabled_codecs(symbol).iter().cloned().collect())
            .unwrap_or_default();
        let needs = layouts
            .map(|layouts| layouts.codecs(symbol).to_vec())
            .unwrap_or_default();
        needs
            .iter()
            .enumerate()
            .map(|(index, ty)| {
                let name = Positional::Codec.name(index);
                self.parameter_codecs
                    .borrow_mut()
                    .insert(ty.clone(), name.clone());
                JsParam {
                    name,
                    ty: Some(self.runtime_type_with_arguments(
                        RuntimeType::MessageCodec,
                        vec![self.compile_type(ty)],
                    )),
                    optional: false,
                }
            })
            .collect()
    }

    /// The codec the item holds of `ty`: the parameter it is handed it in, or the program's
    /// table's, looked up by the identities of what keys it.
    pub(super) fn handed_codec(&self, ty: &Type, span: SpanId) -> Option<JsExpression<'a>> {
        if let Some(name) = self.parameter_codecs.borrow().get(ty) {
            return Some(self.js.ident(name));
        }
        let key = self.tabled_codecs.borrow().get(ty).cloned()?;
        let atoms = key
            .atoms
            .iter()
            .map(|atom| self.layout_value(atom, span))
            .collect::<Option<Vec<_>>>()?;
        Some(self.js.call(
            self.island_member(IslandMember::TabledCodec),
            [
                self.js.string(&key.template.to_string()),
                self.js.array(atoms),
            ],
        ))
    }

    /// `codec.<member>`: the record of `trait_id` the codec the item holds of `ty` holds.
    pub(super) fn codec_record(
        &self,
        ty: &Type,
        trait_id: StdTrait,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let codec = self.handed_codec(ty, span)?;
        let (_, member) = RECORD_MEMBERS.iter().find(|(kept, _)| *kept == trait_id)?;
        Some(self.js.member(codec, member))
    }

    /// The codec parameters a member of a record takes for the codecs each call of the trait's
    /// method `method` hands what meets it, each of its type as `written` puts it where the member
    /// is written.
    pub(crate) fn required_codecs(
        &self,
        method: SymbolId,
        written: &dyn Fn(&Type) -> Type,
    ) -> Vec<JsParam<'a>> {
        let required = self
            .krate
            .layouts_of(method.krate)
            .map(|layouts| layouts.codecs(method).to_vec())
            .unwrap_or_default();
        required
            .iter()
            .enumerate()
            .map(|(index, ty)| JsParam {
                name: Positional::RequiredCodec.name(index),
                ty: Some(self.runtime_type_with_arguments(
                    RuntimeType::MessageCodec,
                    vec![self.compile_type(&written(ty))],
                )),
                optional: false,
            })
            .collect()
    }

    /// The codec parameters a record's factory binds, which its members hand on, by name.
    pub(crate) fn built_codecs(&self, implementation: SymbolId) -> Vec<String> {
        let count = self
            .krate
            .layouts_of(implementation.krate)
            .map_or(0, |layouts| layouts.codecs(implementation).len());
        (0..count)
            .map(|index| Positional::Codec.name(index))
            .collect()
    }

    /// What `call` hands its callee for the codecs it is handed.
    pub(crate) fn handed_codecs(&self, call: &Call, span: SpanId) -> Vec<JsExpression<'a>> {
        self.site_codecs(call.layouts, span)
    }

    /// What the call of `site` hands its callee for the codecs it is handed: `Island.codecOf(wire,
    /// hash, eq, ord, partialOrd, build)` of each type the call puts where the callee names one.
    pub(crate) fn site_codecs(
        &self,
        site: Option<LayoutSite>,
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        let Some(site) = site else {
            return Vec::new();
        };
        let Some(layouts) = self.krate.layouts_of(site.krate) else {
            return Vec::new();
        };
        layouts
            .codec_site(site.index)
            .iter()
            .map(|handed| match handed {
                HandedCodec::Of(argument) => self.codec_of(argument, span),
                HandedCodec::Unread => self.island_member(IslandMember::UnreadCodec),
            })
            .collect()
    }

    /// `Island.codecOf(wire, hash, eq, ord, partialOrd, build)` of `argument`.
    fn codec_of(&self, argument: &CodecArgument, span: SpanId) -> JsExpression<'a> {
        let record =
            |trait_id: StdTrait| self.kept_record(&argument.proofs, trait_id, &argument.ty, span);
        self.js.call(
            self.island_member(IslandMember::CodecOf),
            [
                self.message_wire(&argument.ty, &argument.proofs, span),
                record(StdTrait::Hash),
                record(StdTrait::PartialEq),
                record(StdTrait::Ord),
                record(StdTrait::PartialOrd),
                record(StdTrait::BuildHasher),
            ],
        )
    }

    /// `Island.setTabledCodecs([[template, atoms, codec], ..])`: the program's table of the codec
    /// of each instance generic code looks one up of, of `entries`.
    pub(crate) fn set_tabled_codecs(
        &self,
        entries: &[IdentityEntry],
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let rows = entries.iter().filter_map(|entry| {
            let codec = entry.codec.as_ref()?;
            Some(js.array([
                js.string(&entry.template.to_string()),
                js.array(entry.atoms.iter().map(|atom| js.string(&atom.to_string()))),
                self.codec_of(codec, span),
            ]))
        });
        js.call(
            self.island_member(IslandMember::SetTabledCodecs),
            [js.array(rows)],
        )
    }
}
