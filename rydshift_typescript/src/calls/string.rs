//! String standard calls.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::proc_macro::ProcMacroType;
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::symbol::{CallerLocation, SpanId};
use rydshift_ir::types::{Type, Tys};

mod compound_assign;
mod placed_text;

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::integer::IntMethod;
use super::super::runtime::javascript::ReferenceField;
use super::super::runtime::methods::{FloatMethod, StrMethod};
use super::super::runtime::trait_records::TraitMethod;
use super::records::slice_index::slice_index_proof;
use super::text_patterns::pattern_form;
use crate::decisions::IntegerHolding;
use rydshift_ir::std_item::slice::generic_index;

/// How a string function reaches the runtime.
enum StrCall {
    /// `capacity`, which only a string held as an object keeps.
    Capacity,
    /// What only a string held as an object observes: the room it is given back.
    Room(StrMethod),
    /// `try_reserve` and `try_reserve_exact`: the room, and whether it fits.
    TryRoom(StrMethod),
    /// `Str.method(operands)`.
    Value(StrMethod),
    /// `text = Str.method(text, operands)`: the runtime returns the text as it is afterwards.
    Update(StrMethod),
    /// `[text, result] = Str.method(text, operands)`: the text afterwards, and what the
    /// function returns.
    UpdateWithResult(StrMethod),
    /// `String::new()`.
    Empty,
    /// One text value seen as another: the operand itself.
    Identity,
    Parse,
}

fn str_call(function: StringFunction) -> StrCall {
    match function {
        StringFunction::Capacity => StrCall::Capacity,
        StringFunction::Reserve => StrCall::Room(StrMethod::Reserve),
        StringFunction::ReserveExact => StrCall::Room(StrMethod::ReserveExact),
        StringFunction::TryReserve => StrCall::TryRoom(StrMethod::TryReserve),
        StringFunction::TryReserveExact => StrCall::TryRoom(StrMethod::TryReserveExact),
        StringFunction::ShrinkToFit => StrCall::Room(StrMethod::ShrinkToFit),
        StringFunction::ShrinkTo => StrCall::Room(StrMethod::ShrinkTo),
        StringFunction::New => StrCall::Empty,
        StringFunction::Deref => StrCall::Identity,
        StringFunction::Parse => StrCall::Parse,
        StringFunction::Contains => StrCall::Value(StrMethod::Contains),
        StringFunction::Trim => StrCall::Value(StrMethod::Trim),
        StringFunction::IsEmpty => StrCall::Value(StrMethod::IsEmpty),
        StringFunction::StartsWith => StrCall::Value(StrMethod::StartsWith),
        StringFunction::Len => StrCall::Value(StrMethod::Len),
        StringFunction::ToUppercase => StrCall::Value(StrMethod::ToUppercase),
        StringFunction::StripPrefix => StrCall::Value(StrMethod::StripPrefix),
        StringFunction::Chars => StrCall::Value(StrMethod::Chars),
        StringFunction::CharIndices => StrCall::Value(StrMethod::CharIndices),
        StringFunction::Bytes => StrCall::Value(StrMethod::Bytes),
        StringFunction::Get => StrCall::Value(StrMethod::GetRange),
        StringFunction::GetMut => StrCall::Value(StrMethod::GetRangeMut),
        StringFunction::Find => StrCall::Value(StrMethod::Find),
        StringFunction::Rfind => StrCall::Value(StrMethod::Rfind),
        StringFunction::Split => StrCall::Value(StrMethod::Split),
        StringFunction::SplitWhitespace => StrCall::Value(StrMethod::SplitWhitespace),
        StringFunction::Lines => StrCall::Value(StrMethod::Lines),
        StringFunction::TrimStart => StrCall::Value(StrMethod::TrimStart),
        StringFunction::TrimEnd => StrCall::Value(StrMethod::TrimEnd),
        StringFunction::TrimMatches => StrCall::Value(StrMethod::TrimMatches),
        StringFunction::TrimStartMatches => StrCall::Value(StrMethod::TrimStartMatches),
        StringFunction::TrimEndMatches => StrCall::Value(StrMethod::TrimEndMatches),
        StringFunction::StripSuffix => StrCall::Value(StrMethod::StripSuffix),
        StringFunction::Replace => StrCall::Value(StrMethod::Replace),
        StringFunction::ToLowercase => StrCall::Value(StrMethod::ToLowercase),
        StringFunction::EndsWith => StrCall::Value(StrMethod::EndsWith),
        StringFunction::Repeat => StrCall::Value(StrMethod::Repeat),
        StringFunction::SplitOnce => StrCall::Value(StrMethod::SplitOnce),
        StringFunction::AsBytes => StrCall::Value(StrMethod::AsBytes),
        StringFunction::ToAsciiUppercase => StrCall::Value(StrMethod::ToAsciiUppercase),
        StringFunction::ToAsciiLowercase => StrCall::Value(StrMethod::ToAsciiLowercase),
        StringFunction::MakeAsciiUppercase => StrCall::Update(StrMethod::ToAsciiUppercase),
        StringFunction::MakeAsciiLowercase => StrCall::Update(StrMethod::ToAsciiLowercase),
        StringFunction::EqIgnoreAsciiCase => StrCall::Value(StrMethod::EqIgnoreAsciiCase),
        StringFunction::Index => StrCall::Value(StrMethod::SliceRange),
        StringFunction::Push => StrCall::Update(StrMethod::Push),
        StringFunction::PushStr => StrCall::Update(StrMethod::PushStr),
        StringFunction::Insert => StrCall::Update(StrMethod::Insert),
        StringFunction::InsertStr => StrCall::Update(StrMethod::InsertStr),
        StringFunction::Truncate => StrCall::Update(StrMethod::Truncate),
        StringFunction::Clear => StrCall::Update(StrMethod::Clear),
        StringFunction::Retain => StrCall::Update(StrMethod::Retain),
        StringFunction::Remove => StrCall::UpdateWithResult(StrMethod::Remove),
        StringFunction::Pop => StrCall::UpdateWithResult(StrMethod::Pop),
        StringFunction::SplitOff => StrCall::UpdateWithResult(StrMethod::SplitOff),
        StringFunction::Drain => StrCall::UpdateWithResult(StrMethod::DrainIterRange),
        StringFunction::ReplaceRange => StrCall::Update(StrMethod::ReplaceRange),
    }
}

/// The proofs a string function is handed, and the location of its call, which one Rust tracks
/// the caller of is handed.
#[derive(Clone, Copy)]
pub(crate) struct StringCall<'c> {
    pub impls: &'c [Proof],
    pub caller: Option<CallerLocation>,
}

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn string_call(
        &self,
        function: StringFunction,
        call: StringCall<'_>,
        arguments: &[&Expression],
        output: &Type,
        span: SpanId,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let StringCall { impls, caller } = call;
        let js = &self.js;
        // Text indexed by a type generic code is handed reaches what its `SliceIndex` does.
        if matches!(
            function,
            StringFunction::Get | StringFunction::GetMut | StringFunction::Index
        ) && arguments
                .get(1)
                .is_some_and(|index| generic_index(&index.ty))
            && let Some(indexing) = slice_index_proof(impls)
        {
            let mut operands: Vec<JsExpression<'a>> = values
                .zip(arguments)
                .enumerate()
                .map(|(position, (value, argument))| {
                    // A `&mut str` is handed as the lent text it is.
                    if position == 0 && function != StringFunction::GetMut {
                        self.slice_index_container(value, argument.ty.peel_references(), false)
                    } else {
                        value
                    }
                })
                .collect();
            let member = if function == StringFunction::Get {
                TraitMethod::SliceIndexGet
            } else if function == StringFunction::GetMut {
                TraitMethod::SliceIndexGetMut
            } else {
                operands.extend(self.handed_caller(caller, span));
                TraitMethod::Index
            };
            return self.slice_index_call(member, indexing, operands, span);
        }
        let mut values = values;
        if let Some(placed) = self.placed_text_call(function, arguments, output, &mut values) {
            return placed;
        }
        let call = match (str_call(function), self.program.integers) {
            (StrCall::Value(StrMethod::CharIndices), IntegerHolding::Bigint) => {
                StrCall::Value(StrMethod::CharIndicesWide)
            }
            (call, _) => call,
        };
        let mut values = values
            .into_iter()
            .zip(arguments)
            .map(|(value, argument)| match &argument.ty {
                Type::Reference {
                    mutable: true,
                    pointee,
                } if matches!(pointee.peel_references(), Type::Function { .. }) => {
                    js.member(value, ReferenceField::Value.as_str())
                }
                _ => value,
            })
            .collect::<Vec<_>>()
            .into_iter();
        let objects = self.holds_string_objects();
        match call {
            StrCall::Capacity if objects => js.call(
                self.runtime_member(RuntimeValue::RustString, StrMethod::Capacity.as_str()),
                values,
            ),
            StrCall::Capacity => self.rejected(
                span,
                "rydshift: a string's capacity read in a program that holds strings as text",
            ),
            StrCall::Room(method) if objects => {
                self.string_updated(method, arguments, values, caller, span)
            }
            // The text a `&mut String` refers to is read for its length in bytes.
            StrCall::Room(StrMethod::Reserve | StrMethod::ReserveExact) => {
                let (Some(receiver), Some(additional)) = (values.next(), values.next()) else {
                    return self.rejected(span, "rydshift: a reservation without its operands");
                };
                js.call(
                    self.runtime_member(RuntimeValue::Str, StrMethod::Reserve.as_str()),
                    [
                        js.member(receiver, ReferenceField::Value.as_str()),
                        additional,
                    ],
                )
            }
            StrCall::Room(_) => self.unobserved(values.collect()),
            // A string held as an object is changed through the `&mut` that names it; text is
            // read for its length in bytes, whose room alone is checked.
            StrCall::TryRoom(method) => {
                let (Some(receiver), Some(additional)) = (values.next(), values.next()) else {
                    return self.rejected(span, "rydshift: a reservation without its operands");
                };
                if objects {
                    js.call(
                        self.runtime_member(RuntimeValue::RustString, method.as_str()),
                        [receiver, additional],
                    )
                } else {
                    js.call(
                        self.runtime_member(RuntimeValue::Str, StrMethod::TryReserve.as_str()),
                        [
                            js.member(receiver, ReferenceField::Value.as_str()),
                            additional,
                        ],
                    )
                }
            }
            // A slice of text is read at the range it is indexed by.
            StrCall::Value(StrMethod::SliceRange) => {
                let values = self.texts(values, arguments);
                js.call(
                    self.runtime_member(RuntimeValue::Str, StrMethod::SliceRange.as_str()),
                    self.indexed_operands(values, arguments),
                )
            }
            // A string held as an object knows its length.
            StrCall::Value(method @ (StrMethod::Len | StrMethod::IsEmpty))
                if arguments
                    .first()
                    .is_some_and(|receiver| self.string_object(&receiver.ty)) =>
            {
                js.call(
                    self.runtime_member(RuntimeValue::RustString, method.as_str()),
                    values,
                )
            }
            // What makes a `String` makes the program's; what reads text reads an object's.
            StrCall::Value(method) => {
                let namespace = if self.string_object(output) {
                    RuntimeValue::RustString
                } else {
                    RuntimeValue::Str
                };
                let mut operands = self.texts(values, arguments);
                // A split by a pattern is handed which of Rust's patterns it is, which picks its
                // searcher.
                if method == StrMethod::Split {
                    let Some(form) = arguments
                        .last()
                        .and_then(|pattern| pattern_form(&pattern.ty))
                    else {
                        return self.rejected(
                            span,
                            "rydshift: a search of text by a pattern of no `Pattern` impl",
                        );
                    };
                    operands.push(js.string(form));
                }
                js.call(self.runtime_member(namespace, method.as_str()), operands)
            }
            StrCall::Update(method) => self.string_updated(method, arguments, values, caller, span),
            StrCall::UpdateWithResult(method) => {
                let Some((text, updated)) =
                    self.string_update(method, arguments, values, caller, span)
                else {
                    return self.rejected(span, "rydshift: a string mutation without a receiver");
                };
                let pair = self.spill(
                    "stringMutation",
                    updated,
                    &Type::Tuple(Tys::new(vec![
                        Type::Std(StdType::String, Tys::new(Vec::new())),
                        output.clone(),
                    ])),
                );
                let target = js.target_member(js.ident(&text), ReferenceField::Value.as_str());
                self.push(
                    js.expr_stmt(js.assign(target, js.index(js.ident(&pair), js.number(0.0)))),
                );
                js.index(js.ident(&pair), js.number(1.0))
            }
            StrCall::Empty if objects => js.call(
                self.runtime_member(RuntimeValue::RustString, StrMethod::New.as_str()),
                [],
            ),
            StrCall::Empty => js.string(""),
            StrCall::Identity => match (values.next(), arguments.first()) {
                (Some(value), Some(receiver)) => self.string_viewed(value, &receiver.ty, output),
                (Some(value), None) => value,
                (None, _) => self.rejected(span, "rydshift: a text conversion without a value"),
            },
            StrCall::Parse => self.string_parse(impls, output, span, values),
        }
    }

    /// `as_str`, `as_mut_str` and a `String`'s `Deref`: an object's text, and a `&mut str` of a
    /// `&mut String` whose writes are the string's.
    fn string_viewed(
        &self,
        value: JsExpression<'a>,
        receiver: &Type,
        output: &Type,
    ) -> JsExpression<'a> {
        if !self.holds_string_objects() {
            return value;
        }
        match (receiver, output) {
            (
                Type::Reference {
                    mutable: true,
                    pointee,
                },
                Type::Reference { mutable: true, .. },
            ) if matches!(**pointee, Type::Std(StdType::String, _)) => self.js.call(
                self.runtime_member(RuntimeValue::RustString, StrMethod::LentStr.as_str()),
                [value],
            ),
            (receiver, _) => self.text_of(value, receiver),
        }
    }

    /// The receiver of a mutating `String` method, held in a binding, and the runtime call
    /// that computes the text it holds afterwards.
    /// One Rust tracks the caller of is handed the location of its call last.
    fn string_update(
        &self,
        method: StrMethod,
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        caller: Option<CallerLocation>,
        span: SpanId,
    ) -> Option<(String, JsExpression<'a>)> {
        let js = &self.js;
        let (receiver, argument) = (values.next()?, arguments.first()?);
        let text = self.spill("string", receiver, &argument.ty);
        let mut operands = vec![js.member(js.ident(&text), ReferenceField::Value.as_str())];
        operands.extend(values);
        operands.extend(self.handed_caller(caller, span));
        let namespace = if matches!(argument.ty.peel_references(), Type::Str) {
            RuntimeValue::Str
        } else {
            self.string_namespace()
        };
        let updated = js.call(self.runtime_member(namespace, method.as_str()), operands);
        Some((text, updated))
    }

    /// A mutating `String` method whose value is `()`: the text it holds afterwards written back.
    fn string_updated(
        &self,
        method: StrMethod,
        arguments: &[&Expression],
        values: std::vec::IntoIter<JsExpression<'a>>,
        caller: Option<CallerLocation>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let Some((text, updated)) = self.string_update(method, arguments, values, caller, span)
        else {
            return self.rejected(span, "rydshift: a string mutation without a receiver");
        };
        let target = js.target_member(js.ident(&text), ReferenceField::Value.as_str());
        self.push(js.expr_stmt(js.assign(target, updated)));
        js.undefined()
    }

    /// Each of `values` as text where its argument is a string held as an object.
    fn texts(
        &self,
        values: std::vec::IntoIter<JsExpression<'a>>,
        arguments: &[&Expression],
    ) -> Vec<JsExpression<'a>> {
        values
            .enumerate()
            .map(|(index, value)| match arguments.get(index) {
                Some(argument) => self.text_of(value, &argument.ty),
                None => value,
            })
            .collect()
    }

    fn string_parse(
        &self,
        impls: &[Proof],
        output: &Type,
        span: SpanId,
        values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let Type::Std(StdType::Result, arguments) = output.peel_references() else {
            return self.rejected(span, "rydshift: str::parse without a Result output");
        };
        match arguments.first() {
            Some(Type::Int(int)) => js.call(self.int_method(*int, IntMethod::FromStr), values),
            Some(Type::Float(float)) => js.call(
                self.runtime_member(
                    RuntimeValue::of_float(*float),
                    FloatMethod::FromStr.as_str(),
                ),
                values,
            ),
            // Any other type is parsed by its own `FromStr`: one of the program's, one generic
            // code is handed, and `bool`, `char`, `String`, a `CString` and the buffers of
            // operating-system text and paths, whose records the runtime has.
            Some(
                Type::Adt(..)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Bool
                | Type::Char
                | Type::Std(
                    StdType::String
                    | StdType::NonZero
                    | StdType::IpAddr
                    | StdType::Ipv4Addr
                    | StdType::Ipv6Addr
                    | StdType::SocketAddr
                    | StdType::SocketAddrV4
                    | StdType::SocketAddrV6
                    | StdType::CStr(CStrType::CString)
                    | StdType::Path(PathType::OsString | PathType::PathBuf)
                    | StdType::ProcMacro(ProcMacroType::TokenStream | ProcMacroType::Literal),
                    _,
                ),
            ) => {
                let Some(record) = impls
                    .first()
                    .and_then(|proof| self.trait_record(proof, span))
                else {
                    return self.rejected(span, "rydshift: str::parse has no FromStr proof");
                };
                js.call(js.member(record, TraitMethod::FromStr.as_str()), values)
            }
            Some(
                Type::Unit
                | Type::Never
                | Type::Str
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Std(_, _),
            )
            | None => self.rejected(span, "rydshift: str::parse into a type with no FromStr"),
        }
    }
}
