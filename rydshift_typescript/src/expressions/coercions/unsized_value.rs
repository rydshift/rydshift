//! A value behind a pointer made a trait object where a shared pointer, a cell, a lock or a
//! struct holds it: each of them is made again around the object by the runtime's `Unsized`,
//! sharing what the one it is made of keeps beside its value.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, TSType};
use rydshift_ir::adt::AdtKind;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::dynamic::{DynField, DynMade, UnsizedMethod};

/// Where a value that is unsized is read.
pub(super) struct Held<'h, 'a> {
    pub(super) read: &'h dyn Fn() -> JsExpression<'a>,
    /// What holds it as its `value`, and whether that can be given another while the object lives.
    pub(super) holder: Option<(&'h dyn Fn() -> JsExpression<'a>, Holding)>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Holding {
    /// A shared pointer, whose value changes in place alone while another pointer shares it.
    Fixed,
    Replaced,
}

/// What stands between a pointer and the value it unsizes.
enum Level {
    /// A reference, a box or a wrapper that is the value it holds.
    Transparent(Type, Type),
    /// A type of the runtime's that holds its value.
    Runtime(UnsizedMethod, Type, Type),
    /// A struct, by the key of its last field.
    Struct(String, Type, Type),
    /// The value itself.
    Object,
}

impl<'a> TsCodegen<'_, 'a> {
    fn unsized_level(&self, source: &Type, target: &Type) -> Option<Level> {
        match (source, target) {
            (_, Type::TraitObject(_) | Type::Function { .. }) => Some(Level::Object),
            (
                Type::Reference { pointee: from, .. } | Type::RawPointer { pointee: from, .. },
                Type::Reference { pointee: to, .. } | Type::RawPointer { pointee: to, .. },
            ) => Some(Level::Transparent(
                from.as_ref().clone(),
                to.as_ref().clone(),
            )),
            // A shared borrow of an object is the object.
            (
                Type::TraitObject(_),
                Type::Reference { pointee: to, .. } | Type::RawPointer { pointee: to, .. },
            ) => Some(Level::Transparent(source.clone(), to.as_ref().clone())),
            (Type::Std(std_type, from), Type::Std(_, to)) => {
                let (from, to) = (from.first()?.clone(), to.first()?.clone());
                if let Some(method) = UnsizedMethod::of(*std_type) {
                    return Some(Level::Runtime(method, from, to));
                }
                Some(match std_type {
                    StdType::BufReader | StdType::BufWriter => {
                        Level::Struct("inner".to_owned(), from, to)
                    }
                    // It holds the buffered writer it writes through.
                    StdType::LineWriter => {
                        let buffered =
                            |inner: Type| Type::Std(StdType::BufWriter, vec![inner].into());
                        Level::Struct("inner".to_owned(), buffered(from), buffered(to))
                    }
                    _ => Level::Transparent(from, to),
                })
            }
            (Type::Adt(symbol, from, from_constants), Type::Adt(_, to, to_constants)) => {
                let adt = self.index.adt(*symbol)?;
                let fields = adt.fields()?;
                if fields.kind != AdtKind::Struct {
                    return None;
                }
                let (index, last) = fields
                    .variants
                    .first()?
                    .fields
                    .iter()
                    .enumerate()
                    .next_back()?;
                Some(Level::Struct(
                    self.naming.fields.get(&(*symbol, 0, index))?.clone(),
                    adt.field_type(&last.ty, from, from_constants),
                    adt.field_type(&last.ty, to, to_constants),
                ))
            }
            _ => None,
        }
    }

    /// Whether a pointer of type `source` made one of type `target` is the object itself.
    pub(super) fn unsizes_itself(&self, source: &Type, target: &Type) -> bool {
        match self.unsized_level(source, target) {
            Some(Level::Transparent(source, target)) => self.unsizes_itself(&source, &target),
            Some(Level::Object) => true,
            Some(Level::Runtime(..) | Level::Struct(..)) | None => false,
        }
    }

    /// `value`, a pointer of type `source` to what holds a value `leaf` makes an object of, as one
    /// of type `target`.
    pub(super) fn unsized_pointer(
        &self,
        value: JsExpression<'a>,
        (source, target): (&Type, &Type),
        leaf: &dyn Fn(&Held<'_, 'a>, &Type) -> JsExpression<'a>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let name = self.spill("unsized", value, source);
        let read = || js.ident(&name);
        let held = Held {
            read: &read,
            holder: None,
        };
        let made = self.unsized_held(&held, (source, target), leaf, span);
        if matches!(source, Type::RawPointer { .. }) {
            let null = js.binary(read(), BinaryOperator::StrictEquality, js.null());
            return js.conditional(null, js.null(), made);
        }
        made
    }

    fn unsized_held(
        &self,
        held: &Held<'_, 'a>,
        (source, target): (&Type, &Type),
        leaf: &dyn Fn(&Held<'_, 'a>, &Type) -> JsExpression<'a>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        // The function that makes the object, or what holds it, of what holds its value.
        let making = |holding: Holding, source: &Type, target: &Type| {
            let name = self.names.borrow_mut().fresh("held");
            let holder = || js.ident(&name);
            let read = || js.member(holder(), "value");
            let inner = Held {
                read: &read,
                holder: Some((&holder, holding)),
            };
            let made = self.unsized_held(&inner, (source, target), leaf, span);
            js.arrow_expr(
                vec![JsParam {
                    name: name.clone(),
                    ty: None,
                    optional: false,
                }],
                made,
            )
        };
        match self.unsized_level(source, target) {
            Some(Level::Object) => leaf(held, source),
            Some(Level::Transparent(source, target)) => {
                self.unsized_held(held, (&source, &target), leaf, span)
            }
            Some(Level::Runtime(method, source, target)) => {
                let holding = match method {
                    UnsizedMethod::Rc | UnsizedMethod::Weak => Holding::Fixed,
                    UnsizedMethod::Cell
                    | UnsizedMethod::RefCell
                    | UnsizedMethod::Ref
                    | UnsizedMethod::RefMut
                    | UnsizedMethod::Mutex
                    | UnsizedMethod::RwLock => Holding::Replaced,
                    UnsizedMethod::Struct
                    | UnsizedMethod::Source
                    | UnsizedMethod::Glue
                    | UnsizedMethod::Counted => {
                        return self.rejected(
                            span,
                            "rydshift: a wrapper of the runtime's unsized as another thing",
                        );
                    }
                };
                js.call(
                    self.runtime_member(RuntimeValue::Unsized, method.as_str()),
                    [(held.read)(), making(holding, &source, &target)],
                )
            }
            Some(Level::Struct(key, source, target)) => {
                let (holder, holding) = match held.holder {
                    Some((holder, holding)) => (holder(), holding),
                    None => (
                        js.object([("value".to_owned(), (held.read)())]),
                        Holding::Fixed,
                    ),
                };
                let key = key.parse::<u32>().map_or_else(
                    |_| js.string(&key),
                    |position| js.number(f64::from(position)),
                );
                js.call(
                    self.runtime_member(RuntimeValue::Unsized, UnsizedMethod::Struct.as_str()),
                    [holder, key, making(holding, &source, &target)],
                )
            }
            None => self.rejected(
                span,
                "rydshift: a pointer unsized through what holds no value of its last type",
            ),
        }
    }

    /// The object of the value of type `source` at `held`, with the layout and vtable `pair`
    /// names: its data is written where the value lies, where a method can give it another there.
    pub(super) fn held_object(
        &self,
        held: &Held<'_, 'a>,
        source: &Type,
        pair: &str,
    ) -> JsExpression<'a> {
        let js = &self.js;
        if let Some((holder, holding)) = held.holder
            && (holding == Holding::Replaced || self.reference_is_boxed(source))
        {
            return js.call(
                self.runtime_member(RuntimeValue::Dyn, DynMade::Field.as_str()),
                [holder(), js.string("value"), js.ident(pair)],
            );
        }
        let of_pair = |field: DynField| {
            (
                field.as_str().to_owned(),
                js.member(js.ident(pair), field.as_str()),
            )
        };
        js.object([
            (DynField::Data.as_str().to_owned(), (held.read)()),
            of_pair(DynField::Layout),
            of_pair(DynField::Vtable),
        ])
    }

    /// `pointer`, an `Rc` of an object, as the one of the value, of type `held`, the object was
    /// made of.
    pub(crate) fn counted_value(
        &self,
        pointer: JsExpression<'a>,
        held: TSType<'a>,
    ) -> JsExpression<'a> {
        self.js.call_typed(
            self.runtime_member(RuntimeValue::Unsized, UnsizedMethod::Counted.as_str()),
            vec![held],
            [pointer],
        )
    }
}
