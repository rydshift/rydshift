//! The witnesses of the standard library's impls: the runtime's, by the type they are of.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::iterator_type::{Lender, StdIterator};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use self::plain::Plain;
use self::runtime_values::RuntimeValueKind;
use super::shared::Shared;
use super::values::Valued;
use super::{Witnessed, runtime_type};
use crate::SwiftCodegen;
use crate::runtime::{MODULE, Runtime};
use crate::swift::Type as SwiftType;
use crate::types;

mod errors;
mod iterator_debug;
mod pin;
mod plain;
mod references;
mod runtime_values;
mod sequences;

use self::sequences::{cow_text_equality, sequence_witness};

impl SwiftCodegen<'_> {
    /// The witness of the impl of `witnessed` the standard library has for `ty`, whose nested
    /// proofs `proof` holds.
    pub(super) fn standard_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let name = witnessed.name();
        let nested = |index: usize| -> Option<SwiftType> {
            let Some(inner) = proof.nested.get(index) else {
                self.error(
                    span,
                    "rydshift: an impl of a generic type without its parameter's",
                );
                return None;
            };
            self.witness_type(inner, span)
        };
        let unsupported = || {
            self.unsupported(
                Some(span),
                &format!("the standard library's `{name}` of this type"),
            )
        };
        let absent = || {
            self.error(
                span,
                "rydshift: rustc selected a standard witness for a trait the type does not implement",
            );
            None
        };
        let primitive =
            |runtime: Runtime| runtime_type(runtime, Vec::new()).member(name, Vec::new());
        // A plain value's.
        let plain = |plain: Plain| self.plain_witness(plain, witnessed, ty, proof, span);
        // A pointer's, a cell's or a lock's, over what it holds.
        let shared = |kind: Shared| self.shared_witness(kind, witnessed, ty, proof, span);
        if witnessed == Witnessed::PartialEq
            && let Some(compared) = cow_text_equality(proof)
        {
            return Some(runtime_type(Runtime::CowText, Vec::new()).member(compared, Vec::new()));
        }
        if witnessed == Witnessed::Format(FmtTrait::Debug)
            && let Some(iterator) = self.iterator_debug_witness(ty, proof, span)
        {
            return Some(iterator);
        }
        Some(match ty {
            Type::Std(StdType::FmtArguments, _) => {
                return self.runtime_value_witness(RuntimeValueKind::Arguments, witnessed, span);
            }
            Type::Std(StdType::PanicLocation, _) => {
                return self.runtime_value_witness(RuntimeValueKind::Location, witnessed, span);
            }
            Type::Std(StdType::Waker, _) => {
                return self.runtime_value_witness(RuntimeValueKind::Waker, witnessed, span);
            }
            Type::Std(StdType::Context, _) => {
                return self.runtime_value_witness(RuntimeValueKind::Context, witnessed, span);
            }
            Type::Reference { .. } => return self.reference_witness(witnessed, ty, proof, span),
            Type::Int(_) if witnessed == Witnessed::Hasher => return absent(),
            Type::Int(int) => SwiftType::Named {
                path: vec![MODULE.to_owned(), Runtime::Integer.as_str().to_owned()],
                arguments: vec![types::integer(*int)],
            }
            .member(name, Vec::new()),
            Type::Bool => self.primitive_witness(Runtime::Boolean, ty, witnessed, span)?,
            Type::Char => self.primitive_witness(Runtime::Char, ty, witnessed, span)?,
            Type::Str => self.primitive_witness(Runtime::Str, ty, witnessed, span)?,
            Type::Unit => self.primitive_witness(Runtime::Unit, ty, witnessed, span)?,
            Type::Never => return plain(Plain::Never),
            Type::TraitObject(object)
                if object.trait_id == TraitId::Std(StdTrait::Any)
                    && witnessed == Witnessed::Format(FmtTrait::Debug) =>
            {
                runtime_type(Runtime::DynAny, Vec::new()).member("Debug", Vec::new())
            }
            Type::TraitObject(_) => {
                self.error(
                    span,
                    "rydshift: a trait object's standard witness was not routed through its vtable",
                );
                return None;
            }
            Type::Std(StdType::String, _) => match witnessed {
                Witnessed::PartialEq => {
                    let other = proof.trait_ref.arguments.first().map(Type::peel_references);
                    let compared = if other == Some(&Type::Str) {
                        "PartialEqStr"
                    } else {
                        "PartialEq"
                    };
                    runtime_type(Runtime::RustString, Vec::new()).member(compared, Vec::new())
                }
                Witnessed::Clone
                | Witnessed::Hash
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Format(FmtTrait::Display | FmtTrait::Debug) => {
                    primitive(Runtime::RustString)
                }
                Witnessed::Format(_) | Witnessed::Copy | Witnessed::Hasher => {
                    return absent();
                }
            },
            Type::Std(StdType::Vec, _) => match witnessed {
                Witnessed::Clone
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Format(FmtTrait::Debug) => self
                    .swift_type(ty, Some(span))?
                    .member(sequence_witness(witnessed, proof), vec![nested(0)?]),
                Witnessed::Format(_) | Witnessed::Copy | Witnessed::Hasher => {
                    return absent();
                }
            },
            Type::Std(StdType::VecDeque, _) => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::PartialEq
                | Witnessed::Clone
                | Witnessed::Hash
                | Witnessed::PartialOrd
                | Witnessed::Ord => self
                    .swift_type(ty, Some(span))?
                    .member(name, vec![nested(0)?]),
                Witnessed::Format(_) | Witnessed::Copy | Witnessed::Hasher => return absent(),
            },
            Type::Std(StdType::BTreeMap, arguments) => {
                return self.tree_map_witness(witnessed, ty, arguments, proof, span);
            }
            Type::Std(StdType::BTreeSet | StdType::BinaryHeap, arguments) => {
                return self.element_witness(witnessed, ty, arguments, proof, span);
            }
            Type::Std(StdType::HashMap, arguments) => {
                return self.map_witness(witnessed, ty, arguments, proof, span);
            }
            Type::Std(StdType::HashSet, arguments) => {
                return self.set_witness(witnessed, ty, arguments, proof, span);
            }
            Type::Std(StdType::RandomState | StdType::BuildHasherDefault, _) => {
                return self.state_witness(witnessed, ty, span);
            }
            // `DefaultHasher` is a value, copied by Swift's copy of it.
            Type::Std(StdType::DefaultHasher, _) => match witnessed {
                Witnessed::Hasher => primitive(Runtime::DefaultHasher),
                Witnessed::Format(FmtTrait::Debug) => primitive(Runtime::DefaultHasher),
                Witnessed::Clone => {
                    runtime_type(Runtime::Copied, vec![self.swift_type(ty, Some(span))?])
                }
                Witnessed::Format(_)
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => return absent(),
            },
            // `ToUppercase` and `ToLowercase` write the `char`s they have left.
            Type::Std(mapping @ (StdType::CharToLowercase | StdType::CharToUppercase), _) => {
                match witnessed {
                    Witnessed::Format(FmtTrait::Display) => runtime_type(Runtime::Char, Vec::new())
                        .member("CaseMappingDisplay", Vec::new()),
                    Witnessed::Format(FmtTrait::Debug) => {
                        let name = if matches!(mapping, StdType::CharToLowercase) {
                            "ToLowercaseDebug"
                        } else {
                            "ToUppercaseDebug"
                        };
                        runtime_type(Runtime::Char, Vec::new()).member(name, Vec::new())
                    }
                    Witnessed::Clone => return self.iterator_clone_witness(ty, proof, span),
                    Witnessed::Format(_)
                    | Witnessed::Copy
                    | Witnessed::PartialEq
                    | Witnessed::PartialOrd
                    | Witnessed::Ord
                    | Witnessed::Hash
                    | Witnessed::Hasher => return absent(),
                }
            }
            // A box's impls are its value's, by the impl its value's proof selects.
            Type::Std(StdType::Box, _) => match witnessed {
                Witnessed::Format(FmtTrait::Debug | FmtTrait::Display)
                | Witnessed::Clone
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => self
                    .swift_type(ty, Some(span))?
                    .member(name, vec![nested(0)?]),
                Witnessed::Format(_) | Witnessed::Copy | Witnessed::Hasher => return absent(),
            },
            Type::Float(float) => match witnessed {
                Witnessed::Format(
                    FmtTrait::Display | FmtTrait::Debug | FmtTrait::LowerExp | FmtTrait::UpperExp,
                )
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd => Runtime::Floating
                    .ty(vec![types::float(*float)])
                    .member(name, Vec::new()),
                Witnessed::Format(_) | Witnessed::Ord | Witnessed::Hash | Witnessed::Hasher => {
                    return absent();
                }
            },
            // A `ControlFlow` is held as a result, whose derives it shares but its `Debug`'s names.
            Type::Std(StdType::ControlFlow, arguments) => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::Hash => {
                    let mut parts = Vec::new();
                    for part in arguments {
                        parts.push(self.swift_type(part, Some(span))?);
                    }
                    let member = if witnessed == Witnessed::Format(FmtTrait::Debug) {
                        "ControlFlowDebug"
                    } else {
                        name
                    };
                    // The type holds `Continue`'s argument first; the impl's proofs name `Break`'s.
                    Runtime::RustResult
                        .ty(parts)
                        .member(member, vec![nested(1)?, nested(0)?])
                }
                Witnessed::Format(_)
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hasher => return absent(),
            },
            Type::Std(StdType::Result, arguments) => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::Hash => {
                    let mut parts = Vec::new();
                    for part in arguments {
                        parts.push(self.swift_type(part, Some(span))?);
                    }
                    Runtime::RustResult
                        .ty(parts)
                        .member(name, vec![nested(0)?, nested(1)?])
                }
                Witnessed::PartialOrd | Witnessed::Ord => self
                    .swift_type(ty, Some(span))?
                    .member(name, vec![nested(0)?, nested(1)?]),
                Witnessed::Format(_) | Witnessed::Hasher => return absent(),
            },
            Type::Slice(element) => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => Runtime::Slices
                    .ty(vec![self.swift_type(element, Some(span))?])
                    .member(sequence_witness(witnessed, proof), vec![nested(0)?]),
                Witnessed::Format(_) | Witnessed::Clone | Witnessed::Copy | Witnessed::Hasher => {
                    return absent();
                }
            },
            Type::Array { element, .. } => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => Runtime::Arrays
                    .ty(vec![self.swift_type(element, Some(span))?])
                    .member(sequence_witness(witnessed, proof), vec![nested(0)?]),
                Witnessed::Format(_) | Witnessed::Hasher => return absent(),
            },
            Type::Std(StdType::Option, arguments) => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => {
                    let payload = arguments
                        .iter()
                        .take(1)
                        .map(|payload| self.swift_type(payload, Some(span)));
                    Runtime::Option
                        .ty(payload.collect::<Option<_>>()?)
                        .member(name, vec![nested(0)?])
                }
                Witnessed::Format(_) | Witnessed::Hasher => return absent(),
            },
            Type::Tuple(fields) if let [field] = fields.as_slice() => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq => Runtime::Tuple1
                    .ty(vec![self.swift_type(field, Some(span))?])
                    .member(name, vec![nested(0)?]),
                Witnessed::PartialOrd | Witnessed::Ord | Witnessed::Hash => Runtime::Tuple1
                    .ty(vec![self.swift_type(field, Some(span))?])
                    .member(name, vec![nested(0)?]),
                Witnessed::Format(_) | Witnessed::Hasher => return absent(),
            },
            Type::Tuple(fields)
                if witnessed == Witnessed::Clone && self.drops_partial_clones(fields, span)? =>
            {
                let mut witnesses = Vec::new();
                for (index, field) in fields.iter().enumerate() {
                    witnesses.push(
                        Runtime::DroppingClone
                            .ty(vec![nested(index)?, self.drop_glue_type(field, span)?]),
                    );
                }
                runtime_type(Runtime::DroppingTupleClone, witnesses)
            }
            Type::Tuple(fields) if fields.len() > 1 => {
                let runtime = match witnessed {
                    Witnessed::Format(FmtTrait::Debug) => Runtime::TupleDebug,
                    Witnessed::Clone => Runtime::TupleClone,
                    Witnessed::Copy => Runtime::TupleCopy,
                    Witnessed::PartialEq => Runtime::TuplePartialEq,
                    Witnessed::PartialOrd => Runtime::TuplePartialOrd,
                    Witnessed::Ord => Runtime::TupleOrd,
                    Witnessed::Hash => Runtime::TupleHash,
                    Witnessed::Format(_) | Witnessed::Hasher => return absent(),
                };
                let mut witnesses = Vec::new();
                for index in 0..fields.len() {
                    witnesses.push(nested(index)?);
                }
                runtime_type(runtime, witnesses)
            }
            // A range's impls are those Rust derives over its ends; one the runtime steps
            // clones and compares its integers or `char`s as they are.
            Type::Std(StdType::RangeFull, _) => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::Hash => primitive(Runtime::RustRangeFull),
                Witnessed::Format(_)
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hasher => return absent(),
            },
            Type::Std(
                std_type @ (StdType::Range
                | StdType::RangeInclusive
                | StdType::RangeFrom
                | StdType::RangeTo
                | StdType::RangeToInclusive),
                _,
            ) => {
                let range = self.swift_type(ty, Some(span))?;
                let steps = types::yielded(ty).is_some();
                let copied = matches!(std_type, StdType::RangeTo | StdType::RangeToInclusive);
                match witnessed {
                    Witnessed::Clone | Witnessed::PartialEq if steps => {
                        range.member(name, Vec::new())
                    }
                    Witnessed::Copy if copied => range.member(name, vec![nested(0)?]),
                    Witnessed::Format(FmtTrait::Debug)
                    | Witnessed::Clone
                    | Witnessed::PartialEq
                    | Witnessed::Hash => range.member(name, vec![nested(0)?]),
                    Witnessed::Format(_)
                    | Witnessed::Copy
                    | Witnessed::PartialOrd
                    | Witnessed::Ord
                    | Witnessed::Hasher => return absent(),
                }
            }
            // A `char`'s escape and a string's write what they have left.
            Type::Std(
                StdType::Iterated(
                    StdIterator::Borrowing(Lender::CharEscapeDebug) | StdIterator::StrEscapeDebug,
                ),
                _,
            ) if witnessed == Witnessed::Format(FmtTrait::Display) => {
                self.swift_type(ty, Some(span))?.member(name, Vec::new())
            }
            // A standard iterator's is the runtime's of the class it is.
            Type::Std(..) if witnessed == Witnessed::Clone && types::yielded(ty).is_some() => {
                return self.iterator_clone_witness(ty, proof, span);
            }
            Type::Std(StdType::Reverse, _) => {
                return self.value_witness(Valued::Reverse, witnessed, ty, proof, span);
            }
            Type::Std(StdType::PeekMut, _) => {
                return self.value_witness(Valued::PeekMut, witnessed, ty, proof, span);
            }
            Type::Std(StdType::AssertUnwindSafe, _) => {
                return self.value_witness(Valued::AssertUnwindSafe, witnessed, ty, proof, span);
            }
            Type::Std(StdType::Bound, _) => {
                return self.value_witness(Valued::Bound, witnessed, ty, proof, span);
            }
            Type::Std(StdType::PhantomData, _) => {
                return self.value_witness(Valued::PhantomData, witnessed, ty, proof, span);
            }
            Type::Std(StdType::Cow, _) => {
                return self.value_witness(Valued::Cow, witnessed, ty, proof, span);
            }
            Type::Std(StdType::Pin, arguments) => {
                return self.pin_witness(witnessed, arguments, proof, span);
            }
            // A plain value's: of time, an error's, an ordering's, a thread's and what threads
            // wait on and hand each other.
            Type::Std(std_type, _) if let Some(kind) = Plain::of(*std_type) => return plain(kind),
            Type::Std(StdType::Rc, _) => return shared(Shared::Rc),
            Type::Std(StdType::Weak, _) => return shared(Shared::Weak),
            Type::Std(StdType::Cell, _) if witnessed == Witnessed::PartialOrd => {
                return Some(
                    self.swift_type(ty, Some(span))?
                        .member(name, vec![nested(0)?]),
                );
            }
            Type::Std(StdType::Cell, _) => return shared(Shared::Cell),
            Type::Std(StdType::RefCell, _) if witnessed == Witnessed::PartialOrd => {
                return Some(
                    self.swift_type(ty, Some(span))?
                        .member(name, vec![nested(0)?]),
                );
            }
            Type::Std(StdType::RefCell, _) => return shared(Shared::RefCell),
            Type::Std(StdType::Ref, _) => return shared(Shared::Ref),
            Type::Std(StdType::RefMut, _) => return shared(Shared::RefMut),
            Type::Std(StdType::Mutex, _) => return shared(Shared::Mutex),
            Type::Std(StdType::RwLock, _) => return shared(Shared::RwLock),
            Type::Std(
                StdType::MutexGuard | StdType::RwLockReadGuard | StdType::RwLockWriteGuard,
                _,
            ) => return shared(Shared::LockGuard),
            Type::Std(StdType::PoisonError | StdType::TryLockError, _) => {
                return shared(Shared::LockError);
            }
            // A `ManuallyDrop` is the value it holds. Only `Debug` writes the wrapper.
            Type::Std(StdType::ManuallyDrop, held) => match witnessed {
                Witnessed::Format(FmtTrait::Debug) if let Some(inner) = held.first() => {
                    runtime_type(
                        Runtime::ManuallyDrop,
                        vec![self.swift_type(inner, Some(span))?],
                    )
                    .member(name, vec![nested(0)?])
                }
                Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => nested(0)?,
                Witnessed::Format(_) | Witnessed::Hasher => return absent(),
            },
            // An `UnsafeCell` is the value it holds, and shows none of it.
            Type::Std(StdType::UnsafeCell, held) => match witnessed {
                Witnessed::Format(FmtTrait::Debug) if let Some(inner) = held.first() => {
                    runtime_type(
                        Runtime::UnsafeCell,
                        vec![self.swift_type(inner, Some(span))?],
                    )
                    .member(name, Vec::new())
                }
                Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Format(_)
                | Witnessed::Hasher => return absent(),
            },
            Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Tuple(_)
            | Type::Function { .. }
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_) => return unsupported(),
        })
    }
}
