//! The measure of a value of an unsized type generic code is handed the layout of: the static
//! member of the type's layout enum that reaches its unsized part by the names of the properties
//! around it.

use rydshift_ir::layout::measure::{TailStep, UnsizedMeasure, UnsizedTail};

use super::composer::rust_layout;
use crate::SwiftCodegen;
use crate::body::adts::standard::std_field_member;
use crate::items::adts::field_name;
use crate::runtime::{LayoutName, Runtime};
use crate::swift::{Declaration, Expression, Function, Literal, Param, Statement, Type};

impl SwiftCodegen<'_> {
    /// `static func measured(_ value: Any) -> RustLayout?` of a layout enum, by `measure`.
    pub(super) fn measured_member(&self, measure: &UnsizedMeasure) -> Option<Declaration> {
        let measure_step = Runtime::Layout(LayoutName::MeasureStep).ty(Vec::new());
        let field_step = |name: String| {
            Expression::TypeName(measure_step.clone())
                .member("field")
                .call(vec![Expression::Literal(Literal::String(name))])
        };
        let mut steps = Vec::new();
        for step in &measure.steps {
            steps.push(match step {
                TailStep::Field { symbol, field } => {
                    let named = self.context.index.adt(*symbol).and_then(|adt| {
                        let declared = adt.fields()?.variants.first()?.fields.get(*field)?;
                        Some(field_name(declared, *field))
                    });
                    let Some(named) = named else {
                        self.error_unplaced("rydshift: a measured struct's field has no name");
                        return None;
                    };
                    field_step(named)
                }
                TailStep::Tuple(index) => field_step(format!(".{index}")),
                // A standard type Swift holds as what it holds is no step.
                TailStep::Std(held) => match std_field_member(*held) {
                    Some(_) => Expression::TypeName(measure_step.clone()).member("held"),
                    None => continue,
                },
            });
        }
        let prefixes = measure
            .prefixes
            .iter()
            .map(|prefix| {
                Expression::Tuple(vec![
                    unsigned(prefix.offset),
                    unsigned(prefix.align),
                    unsigned(prefix.packed),
                ])
            })
            .collect();
        let tail_kind = Runtime::Layout(LayoutName::UnsizedTail).ty(Vec::new());
        let tail = match &measure.tail {
            UnsizedTail::Object => Expression::TypeName(tail_kind).member("object"),
            UnsizedTail::Text => Expression::TypeName(tail_kind).member("text"),
            UnsizedTail::Bytes => Expression::TypeName(tail_kind).member("bytes"),
            UnsizedTail::Slice(element) => Expression::TypeName(tail_kind)
                .member("slice")
                .call(vec![rust_layout(element)]),
        };
        let layout = Runtime::Layout(LayoutName::RustLayout).ty(Vec::new());
        let measured = Expression::TypeName(layout.clone())
            .member("measuring")
            .call(vec![
                Expression::Name("value".to_owned()),
                Expression::Array(steps),
                Expression::Array(prefixes),
                tail,
            ]);
        Some(Declaration::Function(Function {
            name: "measured".to_owned(),
            is_static: true,
            generics: Vec::new(),
            params: vec![Param {
                label: None,
                name: "value".to_owned(),
                ty: Type::Any,
                inout: false,
                escaping: false,
            }],
            throws: None,
            output: Type::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![layout],
            },
            requirements: Vec::new(),
            body: Some(vec![Statement::Return(Some(measured))]),
        }))
    }
}

fn unsigned(value: u64) -> Expression {
    Expression::TypeName(Type::named("Swift", &["UInt"])).call(vec![Expression::Literal(
        Literal::Integer {
            magnitude: u128::from(value),
            negative: false,
        },
    )])
}
