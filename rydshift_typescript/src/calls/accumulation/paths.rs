//! The records of `Extend` and `FromIterator` of `PathBuf` and `OsString`: each item viewed as
//! its bytes, by what it is or by the `AsRef` the impl bounds it by, then pushed.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::records::RecordParameter;
use super::super::super::runtime::trait_records::TraitMethod;
use super::{MADE, TAKEN, TAKEN_RECORD};

const ITEM: &str = "item";

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `Extend` of a `PathBuf` or an `OsString`; `None` for any other type.
    pub(super) fn path_extension_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<Option<JsExpression<'a>>> {
        let extended = &bound.trait_ref.self_ty;
        let Type::Std(StdType::Path(path @ (PathType::OsString | PathType::PathBuf)), _) = extended
        else {
            return None;
        };
        Some(self.path_accumulation(bound, *path, true, span))
    }

    /// The record of `FromIterator` of a `PathBuf` or an `OsString`; `None` for any other type.
    pub(super) fn path_collection_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<Option<JsExpression<'a>>> {
        let collected = &bound.trait_ref.self_ty;
        let Type::Std(StdType::Path(path @ (PathType::OsString | PathType::PathBuf)), _) =
            collected
        else {
            return None;
        };
        Some(self.path_accumulation(bound, *path, false, span))
    }

    fn path_accumulation(
        &self,
        bound: &Proof,
        path: PathType,
        extends: bool,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let own = &bound.trait_ref.self_ty;
        let element = bound.trait_ref.types().next()?;
        let iterated = self.stepped_iterable()?;
        let view = self.item_view(element, bound, span)?;
        let glue = self.drop_function(element);
        let target = RecordParameter::Value.as_str();
        let call = |namespace: RuntimeValue, name: &str, operands: Vec<JsExpression<'a>>| {
            self.js.call(self.runtime_member(namespace, name), operands)
        };
        let owned_items = matches!(element, Type::Std(StdType::Path(PathType::OsString), _));
        let cow_items = matches!(element, Type::Std(StdType::Cow, _));
        let made = match (path, extends) {
            (PathType::PathBuf, true) => {
                let operands = [self.extended_target(own), iterated, view];
                call(
                    RuntimeValue::Path,
                    "extendPathsViewed",
                    operands.into_iter().chain(glue).collect(),
                )
            }
            // Each impl of `OsString`'s steps what it is handed in a `for` loop of its own.
            (_, true) => {
                let operands = [self.extended_target(own), iterated, view];
                let extender = if owned_items {
                    "extendViewedOwned"
                } else if cow_items {
                    "extendViewedCows"
                } else {
                    "extendViewed"
                };
                call(
                    RuntimeValue::OsStr,
                    extender,
                    operands.into_iter().chain(glue).collect(),
                )
            }
            (PathType::PathBuf, false) => call(
                RuntimeValue::Path,
                "collectPaths",
                [iterated, view].into_iter().chain(glue).collect(),
            ),
            (_, false) if owned_items => call(RuntimeValue::OsStr, "collectOwned", vec![iterated]),
            (_, false) if cow_items => call(RuntimeValue::OsStr, "collectCows", vec![iterated]),
            (_, false) => call(RuntimeValue::OsStr, "collectViewed", vec![iterated, view]),
        };
        let mut params = Vec::new();
        if extends {
            params.push(JsParam {
                name: target.to_string(),
                ty: Some(self.compile_type(&Type::Reference {
                    mutable: true,
                    pointee: Ty::new(own.clone()),
                })),
                optional: false,
            });
        }
        params.extend([
            JsParam {
                name: RecordParameter::Iterator.as_str().to_string(),
                ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
                optional: false,
            },
            JsParam {
                name: TAKEN_RECORD.to_string(),
                ty: Some(self.iterable_dictionary(element)),
                optional: false,
            },
        ]);
        params.push(self.location_param());
        params.push(self.taken_glue());
        let (method, output) = if extends {
            (TraitMethod::Extend, Type::Unit)
        } else {
            (TraitMethod::FromIter, own.clone())
        };
        let body = self.collect(|| {
            self.push(self.js.ret(Some(made)));
        });
        Some(self.js.object([(
            method.as_str().to_string(),
            self.js.generic_arrow(
                &[TAKEN.to_string(), MADE.to_string()],
                params,
                self.compile_type(&output),
                body,
            ),
        )]))
    }

    /// The buffer an `extend` takes, which generic code may hand as a reference object.
    fn extended_target(&self, extended: &Type) -> JsExpression<'a> {
        let target = self.js.ident(RecordParameter::Value.as_str());
        if self.reference_is_boxed(extended) {
            target
        } else {
            self.js.call(self.runtime(RuntimeValue::Deref), [target])
        }
    }

    /// `(item) => bytes`: an item of `element` as the bytes it is viewed as.
    fn item_view(&self, element: &Type, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let item = self.js.ident(ITEM);
        let viewed = match self.path_text_of(item, element.peel_references()) {
            Some(viewed) => viewed,
            None => {
                let Some(proof) = bound.nested.iter().find(|nested| {
                    nested.trait_ref.trait_id == TraitId::Std(StdTrait::View(ViewTrait::AsRef))
                }) else {
                    self.error(
                        span,
                        "rydshift: a path's `Extend` without the `AsRef` it views each item by",
                    );
                    return None;
                };
                self.view_of(self.js.ident(ITEM), ViewTrait::AsRef, proof, span)
            }
        };
        Some(self.js.arrow_expr(
            vec![JsParam {
                name: ITEM.to_string(),
                ty: Some(self.compile_type(element)),
                optional: false,
            }],
            viewed,
        ))
    }
}
