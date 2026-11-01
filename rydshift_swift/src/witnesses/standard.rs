//! The witnesses of the standard library's impls: the runtime's, by the type they are of.

use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use self::plain::Plain;
use super::shared::Shared;
use super::values::Valued;
use super::{Witnessed, runtime_type};
use crate::SwiftCodegen;
use crate::runtime::{MODULE, Runtime};
use crate::swift::Type as SwiftType;
use crate::types;

mod errors;
mod plain;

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
        let primitive =
            |runtime: Runtime| runtime_type(runtime, Vec::new()).member(name, Vec::new());
        // A plain value's.
        let plain = |plain: Plain| self.plain_witness(plain, witnessed, ty, proof, span);
        // A pointer's, a cell's or a lock's, over what it holds.
        let shared = |kind: Shared| self.shared_witness(kind, witnessed, ty, proof, span);
        Some(match ty {
            Type::Reference { mutable, pointee } => match witnessed {
                // A reference is formatted and compared as what it refers to, by the impl its
                // own holds for that.
                Witnessed::Format(_)
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => {
                    let referred = proof
                        .nested
                        .first()
                        .filter(|inner| inner.trait_ref.self_ty == **pointee);
                    let inner = match referred {
                        Some(referred) => self.witness_type(referred, span)?,
                        None => self.standard_witness(witnessed, pointee, proof, span)?,
                    };
                    // A `&mut` of a value that is not changed in place is a `MutRef` of it.
                    if !*mutable || types::changed_in_place(pointee) {
                        return Some(inner);
                    }
                    match witnessed {
                        Witnessed::Format(FmtTrait::Debug | FmtTrait::Display)
                        | Witnessed::PartialEq
                        | Witnessed::PartialOrd
                        | Witnessed::Ord
                        | Witnessed::Hash => runtime_type(
                            Runtime::MutRef,
                            vec![self.swift_type(pointee, Some(span))?],
                        )
                        .member(name, vec![inner]),
                        Witnessed::Format(_)
                        | Witnessed::Clone
                        | Witnessed::Copy
                        | Witnessed::Hasher => return unsupported(),
                    }
                }
                // A shared reference is copied by Swift's copy of it.
                Witnessed::Clone | Witnessed::Copy => {
                    runtime_type(Runtime::Copied, vec![self.swift_type(ty, Some(span))?])
                }
                // `impl Hasher for &mut H` asks the hasher it borrows.
                Witnessed::Hasher if *mutable => {
                    runtime_type(Runtime::MutRef, vec![self.swift_type(pointee, Some(span))?])
                        .member(name, vec![nested(0)?])
                }
                Witnessed::Hasher => return unsupported(),
            },
            Type::Int(_) if witnessed == Witnessed::Hasher => return unsupported(),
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
            Type::TraitObject(_) => match witnessed {
                Witnessed::Format(FmtTrait::Debug) => primitive(Runtime::DynDebug),
                Witnessed::Format(_)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => {
                    return unsupported();
                }
            },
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
                    return unsupported();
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
                    return unsupported();
                }
            },
            Type::Std(StdType::VecDeque, _) => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::PartialEq
                | Witnessed::Clone
                | Witnessed::Hash => self
                    .swift_type(ty, Some(span))?
                    .member(name, vec![nested(0)?]),
                Witnessed::Format(_)
                | Witnessed::Copy
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hasher => return unsupported(),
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
                Witnessed::Clone => {
                    runtime_type(Runtime::Copied, vec![self.swift_type(ty, Some(span))?])
                }
                Witnessed::Format(_)
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash => return unsupported(),
            },
            // `ToUppercase` and `ToLowercase` write the `char`s they have left.
            Type::Std(StdType::CharToLowercase | StdType::CharToUppercase, _) => match witnessed {
                Witnessed::Format(FmtTrait::Display) => {
                    runtime_type(Runtime::Char, Vec::new()).member("CaseMappingDisplay", Vec::new())
                }
                Witnessed::Clone => return self.iterator_clone_witness(ty, proof, span),
                Witnessed::Format(_)
                | Witnessed::Copy
                | Witnessed::PartialEq
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => return unsupported(),
            },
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
                Witnessed::Format(_) | Witnessed::Copy | Witnessed::Hasher => return unsupported(),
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
                    return unsupported();
                }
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
                Witnessed::Format(_)
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hasher => {
                    return unsupported();
                }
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
                    return unsupported();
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
                Witnessed::Format(_) | Witnessed::Hasher => return unsupported(),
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
                Witnessed::Format(_) | Witnessed::Hasher => return unsupported(),
            },
            Type::Tuple(fields) if let [field] = fields.as_slice() => match witnessed {
                Witnessed::Format(FmtTrait::Debug)
                | Witnessed::Clone
                | Witnessed::Copy
                | Witnessed::PartialEq => Runtime::Tuple1
                    .ty(vec![self.swift_type(field, Some(span))?])
                    .member(name, vec![nested(0)?]),
                Witnessed::Format(_)
                | Witnessed::PartialOrd
                | Witnessed::Ord
                | Witnessed::Hash
                | Witnessed::Hasher => {
                    return unsupported();
                }
            },
            // A tuple's clone drops the clones it made as a later field's panics, which no
            // witness can be handed the drops of.
            Type::Tuple(fields)
                if witnessed == Witnessed::Clone && self.drops_partial_clones(fields, span)? =>
            {
                return self.unsupported(
                    Some(span),
                    "a clone of a tuple whose fields have a destructor handed on as a witness",
                );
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
                    Witnessed::Format(_) | Witnessed::Hasher => return unsupported(),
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
                | Witnessed::Hasher => return unsupported(),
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
                    | Witnessed::Hasher => return unsupported(),
                }
            }
            // A standard iterator's is the runtime's of the class it is.
            Type::Std(..) if witnessed == Witnessed::Clone && types::yielded(ty).is_some() => {
                return self.iterator_clone_witness(ty, proof, span);
            }
            Type::Std(StdType::Reverse, _) => {
                return self.value_witness(Valued::Reverse, witnessed, ty, proof, span);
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
            Type::Std(StdType::Duration, _) => return plain(Plain::Timed(Runtime::RustDuration)),
            Type::Std(StdType::TypeId, _) => return plain(Plain::TypeId),
            Type::Std(StdType::FmtError, _) => return plain(Plain::Timed(Runtime::FmtError)),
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
            Type::Std(StdType::Instant, _) => return plain(Plain::Timed(Runtime::Instant)),
            Type::Std(StdType::SystemTime, _) => return plain(Plain::Timed(Runtime::SystemTime)),
            Type::Std(StdType::SystemTimeError, _) => return plain(Plain::SystemTimeError),
            Type::Std(StdType::TryFromIntError, _) => {
                return plain(Plain::Error(Runtime::TryFromIntError));
            }
            Type::Std(StdType::CharTryFromError, _) => {
                return plain(Plain::Error(Runtime::CharTryFromError));
            }
            Type::Std(StdType::ParseIntError, _) => {
                return plain(Plain::Error(Runtime::ParseIntError));
            }
            Type::Std(StdType::ParseFloatError, _) => {
                return plain(Plain::Error(Runtime::ParseFloatError));
            }
            Type::Std(StdType::ParseBoolError, _) => {
                return plain(Plain::Error(Runtime::ParseBoolError));
            }
            Type::Std(StdType::ParseCharError, _) => {
                return plain(Plain::Error(Runtime::ParseCharError));
            }
            Type::Std(StdType::Utf8Error, _) => return plain(Plain::Error(Runtime::Utf8Error)),
            Type::Std(StdType::FromUtf8Error, _) => {
                return plain(Plain::Error(Runtime::FromUtf8Error));
            }
            Type::Std(StdType::Ordering, _) => return plain(Plain::Ordering),
            Type::Std(StdType::Discriminant, _) => return plain(Plain::Discriminant),
            Type::Std(StdType::Poll, _) => return plain(Plain::Poll),
            Type::Std(StdType::ExitCode, _) => return plain(Plain::Error(Runtime::ExitCode)),
            // A `ManuallyDrop` is the value it holds, written inside its name.
            Type::Std(StdType::ManuallyDrop, held)
                if witnessed == Witnessed::Format(FmtTrait::Debug)
                    && let Some(inner) = held.first() =>
            {
                runtime_type(
                    Runtime::ManuallyDrop,
                    vec![self.swift_type(inner, Some(span))?],
                )
                .member(name, vec![nested(0)?])
            }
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

/// The name of the witness of `witnessed` of a sequence: one of `PartialEq` by the shape of what
/// it is compared with, which is a vector, an array or a slice of the same shape otherwise.
fn sequence_witness(witnessed: Witnessed, proof: &Proof) -> &'static str {
    if witnessed != Witnessed::PartialEq {
        return witnessed.name();
    }
    let compared = proof.trait_ref.arguments.first().map(Type::peel_references);
    let own = proof.trait_ref.self_ty.peel_references();
    match compared {
        Some(Type::Array { .. }) if !matches!(own, Type::Array { .. }) => "PartialEqArray",
        Some(Type::Slice(_)) if !matches!(own, Type::Slice(_)) => "PartialEqSlice",
        Some(Type::Std(StdType::Vec, _)) if !matches!(own, Type::Std(StdType::Vec, _)) => {
            "PartialEqVec"
        }
        Some(_) | None => "PartialEq",
    }
}
