//! The impl's own `fold` and `try_fold` in an `Iterator` record.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::{Param as JsParam, TypeParam};
use super::super::super::runtime::RuntimeType;
use super::super::super::runtime::iterator_overrides::IteratorOverride;
use super::super::super::runtime::records::RecordParameter;

/// The member's parameter that takes the codecs a call of the program's hands an impl's own.
pub(super) const FOLD_CODECS: &str = "foldCodecs";

impl<'a> TsCodegen<'_, 'a> {
    /// What a record's `fold` or `try_fold` hands `function`, the impl's own, after the
    /// iterator, the initial value and the folder: through the impl's record, its member's
    /// codecs as it is handed them; called itself, nothing for its bounds' records and its
    /// layouts, which only a call of the program's would hand, then each codec it needs of what
    /// its own type parameters build, of those the call handed or the runtime's handle.
    pub(super) fn fold_codec_arguments(
        &self,
        function: &rydshift_ir::item::Function,
        through_record: bool,
    ) -> Vec<JsExpression<'a>> {
        if through_record {
            return vec![self.js.ident(FOLD_CODECS)];
        }
        let codecs = self
            .krate
            .layouts_of(function.symbol.krate)
            .map_or(0, |layouts| layouts.codecs(function.symbol).len());
        if codecs == 0 {
            return Vec::new();
        }
        let bounds = function
            .generics
            .bounds
            .iter()
            .enumerate()
            .filter(|(index, bound)| self.bound_dictionary(*index, bound).is_some())
            .count();
        let layouts = self.needed_layouts(function.symbol).len();
        let mut handed: Vec<JsExpression<'a>> = (0..bounds.saturating_add(layouts))
            .map(|_| self.js.undefined())
            .collect();
        if function.caller.tracks() {
            handed.push(self.js.undefined());
        }
        handed.extend((0..codecs).map(|index| {
            oxc_ast::ast::Expression::new_ts_as_expression(
                oxc_span::SPAN,
                self.js.call(
                    self.island_member(
                        super::super::super::runtime::island::IslandMember::FoldCodec,
                    ),
                    [
                        self.js.ident(FOLD_CODECS),
                        self.js.number(crate::index_number(index)),
                    ],
                ),
                self.js.ty_never(),
                &self.js,
            )
        }));
        handed
    }

    /// `fold<A>(iterator, initial, folder)` of a record: the impl's own `fold`, `function`,
    /// given the iterator `params` and `arguments` begin with.
    pub(super) fn own_fold_member(
        &self,
        mut params: Vec<JsParam<'a>>,
        mut arguments: Vec<JsExpression<'a>>,
        callee: JsExpression<'a>,
        item: &Type,
        handed: Vec<JsExpression<'a>>,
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
        params.push(JsParam {
            name: FOLD_CODECS.to_string(),
            ty: Some(self.js.ty_unknown()),
            optional: true,
        });
        arguments.extend(handed);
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
        handed: Vec<JsExpression<'a>>,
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
        params.push(JsParam {
            name: FOLD_CODECS.to_string(),
            ty: Some(self.js.ty_unknown()),
            optional: true,
        });
        arguments.extend(handed);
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

    /// `tryForEach<B>(iterator, visitor)` of a record: the impl's own `try_for_each`, whose
    /// visitor and result are the runtime's `ControlFlow` of nothing.
    pub(super) fn own_try_for_each_member(
        &self,
        mut params: Vec<JsParam<'a>>,
        mut arguments: Vec<JsExpression<'a>>,
        callee: JsExpression<'a>,
        item: &Type,
    ) -> (String, JsExpression<'a>) {
        let stop = "Stop";
        let flow = || {
            self.runtime_type_with_arguments(
                RuntimeType::ControlFlow,
                vec![
                    self.js.ty_ref(stop, Vec::new()),
                    self.compile_type(&Type::Unit),
                ],
            )
        };
        let visitor = self.js.ty_function(
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.compile_type(item)),
                optional: false,
            }],
            flow(),
        );
        params.push(JsParam {
            name: "visitor".to_string(),
            ty: Some(visitor),
            optional: false,
        });
        arguments.push(self.js.ident("visitor"));
        let call = self.js.call(callee, arguments);
        (
            IteratorOverride::TryForEach.as_str().to_string(),
            self.js.constrained_arrow_expr(
                vec![TypeParam {
                    name: stop.to_string(),
                    constraint: None,
                }],
                params,
                Some(flow()),
                call,
            ),
        )
    }
}
