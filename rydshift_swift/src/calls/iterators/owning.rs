//! A closure that owns a value with a destructor handed to the standard library by value: the
//! runtime's `Owning`, which the library calls through a closure of what it takes, and which is
//! dropped where Rust drops the closure: as the adapter that holds it drops, once the method
//! it is handed to returns or panics, or, for one called by value, as that call ends.

use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_sites::{IteratorsSite, LibrarySite};
use rydshift_ir::symbol::{CallerLocation, SpanId, StdPanicSite};
use rydshift_ir::types::{Cloning, Type};

use crate::body::Lowering;
use crate::body::addressed_references::copied::{copy_lent, function_value_span};
use crate::body::addressed_references::given::fed_item;
use crate::body::addressed_references::{fixed, unplaced_slice};
use crate::body::locations::std_location;
use crate::calls::handed_closure;
use crate::drops::drop_each;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

/// Which line of the library's a closure it is handed is told it is called from.
#[derive(Clone, Copy)]
enum Sited {
    /// Each of its calls' own, which the runtime hands.
    EachCall,
    /// The one line it calls a callable of a type parameter from, and the line of the function
    /// trait's method it calls it through, as generic code marks it.
    At(CallerLocation, CallerLocation),
    /// None that a closure reads: what it takes is a function's, which reads the trait's line.
    Unread,
}

/// How the library calls a closure it is handed.
#[derive(Clone, Copy)]
pub(crate) enum Called {
    /// By reference, as often as it calls it: what the closure owns is dropped once the library
    /// lets go of it.
    ByReference,
    /// By reference, from the one line a search of text matches a `char` by its pattern from.
    ByPattern,
    /// By value, once at most: what its body leaves of what it owns is dropped as that call ends,
    /// and the whole of it as the method returns where it is never called.
    ByValue,
}

/// What the library calls a callable with.
struct Feeds {
    /// What the receiver of the call it is handed to yields or holds.
    item: Option<Type>,
    /// Whether it is a closure written where it is handed, which takes what it is fed.
    written: bool,
    /// Where it is a function of the program's made a value, which the body says it lends.
    function: Option<SpanId>,
}

/// What a closure takes, each parameter by its name and type.
type Taken = Vec<(String, SwiftType)>;

impl<'ir> Lowering<'ir, '_> {
    /// `values`, of `arguments`, each that is a closure owning a value with glue held in a
    /// constant of its own, made where Rust makes it, and replaced by a closure that calls it:
    /// the constants, in order. `function` is the iterator's method they are handed to, where
    /// they are handed to one.
    pub(crate) fn owned_closures(
        &mut self,
        values: &mut [SwiftExpression],
        arguments: &'ir [Expression],
        function: Option<IterFunction>,
        called: Called,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<SwiftExpression>> {
        let mut held = Vec::new();
        // What the receiver holds of its type arguments, a map's value or a vector's element,
        // it stores as it is: no closure it calls.
        let stored = if let Some(Type::Std(_, parts)) = arguments
            .first()
            .map(|receiver| receiver.ty.peel_references())
        {
            parts.as_slice()
        } else {
            &[]
        };
        for (position, argument) in arguments.iter().enumerate() {
            // An iterator's method is handed what it steps first, no closure the library calls,
            // though a value of the program's may be both; only what makes an iterator of a
            // closure takes none. Any other function is handed its closures where they are.
            let receiver = position == 0 && function.is_some_and(|called| !made_of_closure(called));
            if receiver || stored.contains(&argument.ty) {
                continue;
            }
            // The library hands it the line of each of its calls, which the closure written takes,
            // or the one line generic code marks a callable of a type parameter with.
            let sited = if tracking(argument) || function == Some(IterFunction::Map) {
                Sited::EachCall
            } else if let Some((caller, trait_caller)) = located(argument) {
                Sited::At(caller, trait_caller)
            } else {
                Sited::Unread
            };
            // An adapter keeps a remade closure as its `Owning`, so its `Clone` can rebuild it:
            // `map` its located one too.
            if function.is_some_and(keeps_remade)
                && (!tracking(argument) || function == Some(IterFunction::Map))
                && matches!(
                    &argument.ty,
                    Type::Function {
                        cloning: Cloning::Remakes,
                        ..
                    }
                )
            {
                continue;
            }
            // One that takes the locations a call hands is handed those the library's does.
            let owning = self.module.is_owning(&argument.ty);
            // A shared borrow of an `Owning` is the `Owning`, which stays its owner's.
            let lent = self.lends_owning(&argument.ty);
            let feeds = Feeds {
                item: arguments
                    .first()
                    .and_then(|receiver| fed_item(&receiver.ty)),
                written: handed_closure(argument).is_some(),
                function: function_value_span(argument),
            };
            let turned = !feeds.written && self.feeds_values(&feeds, &argument.ty);
            if !owning && !lent && !turned && !self.module.takes_locations(&argument.ty) {
                continue;
            }
            let Some((earlier, rest)) = values.split_at_mut_checked(position) else {
                self.module.error(
                    span,
                    "rydshift: a closure handed to the library without its value",
                );
                return None;
            };
            let Some(value) = rest.first_mut() else {
                self.module.error(
                    span,
                    "rydshift: a closure handed to the library without its value",
                );
                return None;
            };
            for before in earlier.iter_mut() {
                if !self.settled(before) {
                    *before = self.spill(before.clone(), out);
                }
            }
            if !owning {
                *value = self.library_called(
                    value.clone(),
                    &argument.ty,
                    sited,
                    (called, &feeds),
                    span,
                    out,
                )?;
                continue;
            }
            let owning = self.spill(value.clone(), out);
            *value =
                self.owning_called(owning.clone(), &argument.ty, sited, (called, &feeds), span)?;
            // One that owns nothing with glue, made again by its clone, has nothing to drop.
            if self.module.has_glue(&argument.ty, span)? {
                held.push(owning);
            }
        }
        Some(held)
    }

    /// A closure that calls `owning`, the runtime's `Owning` of a value of `ty`, with what it
    /// takes, and drops it as the call ends where it is `called` by value.
    fn owning_called(
        &mut self,
        owning: SwiftExpression,
        ty: &Type,
        sited: Sited,
        (called, feeds): (Called, &Feeds),
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let function = match ty {
            Type::Std(StdType::Box, held) => held.first(),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => Some(ty),
        };
        let Some((params, output)) =
            function.and_then(|function| self.module.callable_signature(function))
        else {
            self.module.error(
                span,
                "rydshift: a closure that owns a value without what it takes",
            );
            return None;
        };
        let (mut taken, mut handed) = self.taken_from_library(&params, feeds, span)?;
        if function.is_some_and(|function| self.module.takes_locations(function)) {
            handed.extend(self.library_locations(sited, called, &mut taken, span)?);
        }
        let output = self.ty(&output, span)?;
        let made = owning.clone().member("call").call(handed).tried();
        let made = match called {
            Called::ByReference | Called::ByPattern => made,
            Called::ByValue => cleaned_up(made, output.clone(), vec![owning]),
        };
        Some(SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output,
            body: vec![Statement::Return(Some(made))],
        })
    }

    /// Whether the library calls a callable of `ty` with values where it takes `MutRef`s.
    fn feeds_values(&self, feeds: &Feeds, ty: &Type) -> bool {
        self.module.called_signature(ty).is_some_and(|(params, _)| {
            params.iter().any(|param| {
                self.module.held_reference(param) && feeds.item.as_ref() != Some(param)
            })
        })
    }

    /// What a closure the library calls takes, for a callable of `params`, and what it hands the
    /// callable: a value the library feeds where that takes a `MutRef` is one of no place, but for a
    /// closure written where it is handed, which takes the value.
    fn taken_from_library(
        &mut self,
        params: &[Type],
        feeds: &Feeds,
        span: SpanId,
    ) -> Option<(Taken, Vec<SwiftExpression>)> {
        let mut taken = Vec::new();
        let mut handed = Vec::new();
        for (position, param) in params.iter().enumerate() {
            let name = self.fresh("argument");
            let value = SwiftExpression::Name(name.clone());
            let (ty, value) = match param {
                Type::Reference { pointee, .. }
                    if self.module.held_reference(param) && feeds.item.as_ref() != Some(param) =>
                {
                    // A copy of the item lent a function of the program's lies where it is kept.
                    let copied = feeds
                        .function
                        .filter(|_| !feeds.written && feeds.item.as_ref() == Some(pointee.as_ref()))
                        .and_then(|function| self.lent_value_copy(function, position, pointee));
                    let turned = if feeds.written {
                        value
                    } else if let Some(size) = copied {
                        copy_lent(value, size)
                    } else if matches!(**pointee, Type::Slice(_)) {
                        unplaced_slice(value)
                    } else {
                        fixed(value)
                    };
                    (self.ty(pointee, span)?, turned)
                }
                _ => (self.ty(param, span)?, value),
            };
            taken.push((name, ty));
            handed.push(value);
        }
        Some((taken, handed))
    }

    /// Whether `ty` is a shared borrow of a callable held as the runtime's `Owning`.
    fn lends_owning(&self, ty: &Type) -> bool {
        matches!(ty, Type::Reference { mutable: false, pointee }
            if self.module.is_owning(pointee.peel_references()))
    }

    /// `value`, a function value of `ty` that the call owns nothing with glue of, as a closure of
    /// what it takes that calls it, and hands it the locations the library's call does where it
    /// takes them.
    fn library_called(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        sited: Sited,
        (called, feeds): (Called, &Feeds),
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some((params, output)) = self.module.called_signature(ty) else {
            self.module.error(
                span,
                "rydshift: a function value handed to the library without what it takes",
            );
            return None;
        };
        let function = if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        };
        let (mut taken, mut handed) = self.taken_from_library(&params, feeds, span)?;
        if self.module.takes_locations(ty) {
            handed.extend(self.library_locations(sited, called, &mut taken, span)?);
        }
        let function = if self.lends_owning(ty) {
            function.member("call")
        } else {
            function
        };
        Some(SwiftExpression::Closure {
            params: taken,
            throws: Some(panics()),
            output: self.ty(&output, span)?,
            body: vec![Statement::Return(Some(function.call(handed).tried()))],
        })
    }

    /// The locations the library hands a function value that takes them, as Rust's do: where its
    /// own code calls it, which a `#[track_caller]` closure reads, and the line of the method of
    /// the function trait it calls it through, which a function reads. Where the library calls it
    /// from more than one line, `sited`, the runtime hands them itself, each call its own, so the
    /// closure written takes them, as `taken`.
    fn library_locations(
        &mut self,
        sited: Sited,
        called: Called,
        taken: &mut Vec<(String, SwiftType)>,
        span: SpanId,
    ) -> Option<[SwiftExpression; 2]> {
        let site = match called {
            Called::ByReference | Called::ByPattern => LibrarySite::FnMutCallMut,
            Called::ByValue => LibrarySite::FnOnceCallOnce,
        };
        match sited {
            Sited::EachCall => Some(["caller", "trait_caller"].map(|name| {
                let name = self.fresh(name);
                taken.push((name.clone(), Runtime::Location.ty(Vec::new())));
                SwiftExpression::Name(name)
            })),
            Sited::At(caller, trait_caller) => Some([
                self.caller_location(caller, span)?,
                self.caller_location(trait_caller, span)?,
            ]),
            Sited::Unread => Some([
                match called {
                    Called::ByPattern => std_location(StdPanicSite::Iterators(
                        IteratorsSite::StrPatternPredicateCalled,
                    )),
                    Called::ByReference | Called::ByValue => {
                        Runtime::Location.value().member("libraryCall")
                    }
                },
                std_location(StdPanicSite::Library(site)),
            ]),
        }
    }

    /// `made`, of `output`, then the drop of each of `dropped` once it is made, and as it panics.
    pub(crate) fn dropping_after_made(
        &self,
        made: SwiftExpression,
        dropped: Vec<SwiftExpression>,
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        Some(cleaned_up(made, self.ty(output, span)?, dropped))
    }

    /// `made`, followed by any owning closures the standard-library call has finished with.
    pub(crate) fn dropping_owned_after_made(
        &self,
        made: SwiftExpression,
        owned: Vec<SwiftExpression>,
        output: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        if owned.is_empty() {
            Some(made)
        } else {
            self.dropping_after_made(made, owned, output, span)
        }
    }
}

/// `made`, of `output`, then the drop of each of `dropped`, the runtime's `Owning`s, once it is
/// made, and as it panics.
fn cleaned_up(
    made: SwiftExpression,
    output: SwiftType,
    dropped: Vec<SwiftExpression>,
) -> SwiftExpression {
    let drops = dropped
        .into_iter()
        .map(|value| {
            vec![Statement::Expression(
                value.member("drop").call(Vec::new()).tried(),
            )]
        })
        .collect();
    let closure = |output: SwiftType, body: Vec<Statement>| SwiftExpression::Closure {
        params: Vec::new(),
        throws: Some(panics()),
        output,
        body,
    };
    Runtime::Panics
        .value()
        .member("withCleanup")
        .call(vec![
            closure(output, vec![Statement::Return(Some(made))]),
            closure(SwiftType::unit(), drop_each(drops)),
        ])
        .tried()
}

/// Whether `function` makes an iterator that keeps a closure in its remakable `Owning` form.
fn keeps_remade(function: IterFunction) -> bool {
    matches!(
        function,
        IterFunction::Map
            | IterFunction::Filter
            | IterFunction::FilterMap
            | IterFunction::MapWhile
            | IterFunction::Inspect
            | IterFunction::SkipWhile
            | IterFunction::TakeWhile
            | IterFunction::Scan
            | IterFunction::FlatMap
            | IterFunction::FlatMapFused
            | IterFunction::Successors
            | IterFunction::FromFn
            | IterFunction::OnceWith
            | IterFunction::RepeatWith
    )
}

/// Whether `function` makes an iterator of the closure it takes first, which is no receiver.
pub(super) fn made_of_closure(function: IterFunction) -> bool {
    matches!(
        function,
        IterFunction::FromFn | IterFunction::OnceWith | IterFunction::RepeatWith
    )
}

/// The one line of the library's that generic code marks `argument`, a callable of a type
/// parameter, as called from.
const fn located(argument: &Expression) -> Option<(CallerLocation, CallerLocation)> {
    if let ExpressionKind::Coerce {
        kind: CoercionKind::Located {
            caller,
            trait_caller,
        },
        ..
    } = &argument.kind
    {
        Some((*caller, *trait_caller))
    } else {
        None
    }
}

/// Whether `argument` is a callable the runtime hands the line of each of the library's calls of.
pub(crate) const fn tracking(argument: &Expression) -> bool {
    matches!(
        argument.kind,
        ExpressionKind::Coerce {
            kind: CoercionKind::Tracking,
            ..
        }
    )
}
