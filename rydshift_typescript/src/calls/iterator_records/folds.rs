//! The impl's own `fold` and `try_fold` in an `Iterator` record.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::{Param as JsParam, TypeParam};
use super::super::super::runtime::RuntimeType;
use super::super::super::runtime::iterator::IteratorOverride;
use super::super::super::runtime::records::RecordParameter;

impl<'a> TsCodegen<'_, 'a> {
    /// `fold<A>(iterator, initial, folder)` of a record: the impl's own `fold`, `function`,
    /// given the iterator `params` and `arguments` begin with.
    pub(super) fn own_fold_member(
        &self,
        mut params: Vec<JsParam<'a>>,
        mut arguments: Vec<JsExpression<'a>>,
        callee: JsExpression<'a>,
        item: &Type,
    ) -> (String, JsExpression<'a>) {
        let folded = "Folded";
        let accumulated = || self.js.ty_ref(folded, Vec::new());
        let folder = self.js.ty_function(
            vec![
                JsParam {
                    name: "accumulated".to_string(),
                    ty: Some(accumulated()),
                    optional: false,
                },
                JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(self.compile_type(item)),
                    optional: false,
                },
            ],
            accumulated(),
        );
        params.push(JsParam {
            name: "initial".to_string(),
            ty: Some(accumulated()),
            optional: false,
        });
        params.push(JsParam {
            name: "folder".to_string(),
            ty: Some(folder),
            optional: false,
        });
        arguments.push(self.js.ident("initial"));
        arguments.push(self.js.ident("folder"));
        let call = self.js.call(callee, arguments);
        (
            IteratorOverride::Fold.as_str().to_string(),
            self.js.constrained_arrow_expr(
                vec![TypeParam {
                    name: folded.to_string(),
                    constraint: None,
                }],
                params,
                Some(accumulated()),
                call,
            ),
        )
    }

    /// `tryFold<A, B>(iterator, initial, folder)` of a record: the impl's own `try_fold`.
    pub(super) fn own_try_fold_member(
        &self,
        mut params: Vec<JsParam<'a>>,
        mut arguments: Vec<JsExpression<'a>>,
        callee: JsExpression<'a>,
        item: &Type,
    ) -> (String, JsExpression<'a>) {
        let accumulated = "Accumulated";
        let stop = "Stop";
        let accumulated_type = || self.js.ty_ref(accumulated, Vec::new());
        let stop_type = || self.js.ty_ref(stop, Vec::new());
        let flow = || {
            self.runtime_type_with_arguments(
                RuntimeType::ControlFlow,
                vec![stop_type(), accumulated_type()],
            )
        };
        let folder = self.js.ty_function(
            vec![
                JsParam {
                    name: "accumulated".to_string(),
                    ty: Some(accumulated_type()),
                    optional: false,
                },
                JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(self.compile_type(item)),
                    optional: false,
                },
            ],
            flow(),
        );
        params.push(JsParam {
            name: "initial".to_string(),
            ty: Some(accumulated_type()),
            optional: false,
        });
        params.push(JsParam {
            name: "folder".to_string(),
            ty: Some(folder),
            optional: false,
        });
        arguments.push(self.js.ident("initial"));
        arguments.push(self.js.ident("folder"));
        let call = self.js.call(callee, arguments);
        (
            IteratorOverride::TryFold.as_str().to_string(),
            self.js.constrained_arrow_expr(
                vec![
                    TypeParam {
                        name: accumulated.to_string(),
                        constraint: None,
                    },
                    TypeParam {
                        name: stop.to_string(),
                        constraint: None,
                    },
                ],
                params,
                Some(flow()),
                call,
            ),
        )
    }
}
