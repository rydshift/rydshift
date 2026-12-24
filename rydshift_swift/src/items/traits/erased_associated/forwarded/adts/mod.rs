//! A value of a struct or an enum of the crate's that a forwarding enum's requirement takes or
//! gives, of the protocol's associated types as the enum declares them on one side and as the
//! opened witness does on the other: made again of each of its fields as the other side's, as a
//! move of it moves each field, an enum's of the variant it is, by a function of the type's. One
//! that keeps its destructor keeps, made again, one that runs the original's over a view of
//! itself (`kept.rs`), and a trait object of the crate's crosses as the module's crossed conformer
//! of its trait (`objects.rs`). A type that holds an object whose trait's methods have bounds of
//! their own is handed, beside each closure, a recaster that makes the one parameter the other
//! (`recasting.rs`). A value in a place both sides reach is made by a function of its own, whose
//! objects of the runtime's are views of the other's (`Crossing::Placed`).

mod kept;
pub(crate) mod local;
mod objects;
pub(super) mod recasting;
mod written;

use std::cell::RefCell;

use rydshift_ir::adt::{Adt, AdtKind, Fields};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use crate::SwiftCodegen;
use crate::body::adts::built;
use crate::drops::KEPT_DESTRUCTOR;
use crate::items::adts::accessor;
use crate::items::field_name;
use crate::items::recast::{Crossing, Leaf, Remade, recast_crossing};
use crate::items::recasters::{Recasting, recaster, recaster_crossing};
use crate::swift::{
    Argument, Declaration, Expression, Function, Generic, Param, Statement, Type as SwiftType,
};
use recasting::{recaster_params, through_made};
use written::{arms_body, substituted};

/// What makes a struct or an enum of the crate's of the other side's: a function of the type's
/// declared beside the enum `prefix`, generic at what each of the type's parameters is on either
/// side and handed what makes one of the other, and back where the type holds one that keeps its
/// destructor, which makes each field again and calls itself where the type holds itself.
pub(super) struct Adts<'codegen, 'ir> {
    pub(super) codegen: &'codegen SwiftCodegen<'ir>,
    pub(super) prefix: String,
    /// Where what the enum cannot make is reported.
    pub(super) place: SpanId,
    /// The recasters of the enum's associated types (`Beside::through`).
    pub(super) through: Vec<String>,
    /// The function of each type declared so far, by the type's path and how its value crosses.
    pub(super) declared: RefCell<Vec<(Vec<String>, RecastFunction)>>,
    /// The path of each type whose recaster is declared so far (`recasting.rs`).
    pub(super) recasters: RefCell<Vec<Vec<String>>>,
    pub(super) functions: RefCell<Vec<Declaration>>,
    /// How a borrow the caller holds by value is placed, by its type (`local::laid_lent`).
    pub(super) laid: Vec<(SwiftType, local::Laying)>,
}

/// The function that makes a type of the crate's of the other side's, whether it is handed what
/// makes each of the type's parameters back as well, whether it is handed a recaster of each,
/// where the type holds an object whose trait's methods have bounds of their own, and how the
/// value it makes crosses, each object of a value in a place a view of the other's, which takes
/// back what makes each parameter back.
#[derive(Clone)]
pub(super) struct RecastFunction {
    name: String,
    backs: bool,
    recasts: bool,
    crossing: Crossing,
}

/// The paths and arguments of `from` and `to`, where both are the same named type.
fn same_named<'ty>(
    from: &'ty SwiftType,
    to: &'ty SwiftType,
) -> Option<(&'ty [String], &'ty [SwiftType], &'ty [SwiftType])> {
    let (
        SwiftType::Named {
            path: from_path,
            arguments: from_arguments,
        },
        SwiftType::Named {
            path: to_path,
            arguments: to_arguments,
        },
    ) = (from, to)
    else {
        return None;
    };
    (from_path == to_path && from_arguments.len() == to_arguments.len()).then_some((
        from_path.as_slice(),
        from_arguments.as_slice(),
        to_arguments.as_slice(),
    ))
}

/// The closure that makes a value of `from` one of `to`, crossing as `crossing`, by `recast`
/// through `remade`.
fn part_closure(
    (from, to): (&SwiftType, &SwiftType),
    leaf: Leaf<'_>,
    remade: &dyn Remade,
    crossing: Crossing,
) -> Option<Expression> {
    Some(Expression::Closure {
        params: vec![("part".to_owned(), from.clone())],
        throws: None,
        output: to.clone(),
        body: vec![Statement::Return(Some(recast_crossing(
            Expression::name("part"),
            (from, to),
            leaf,
            remade,
            crossing,
        )?))],
    })
}

/// A call of `function` with `value`, of a type whose parameters are `from` on its side and `to`
/// on the other, handed for each what makes one of the other, and back where it takes that, and
/// the recaster of each `recasting` names where it takes those.
fn called(
    function: &RecastFunction,
    value: Expression,
    (from, to): (&[SwiftType], &[SwiftType]),
    leaf: Leaf<'_>,
    (remade, recasting): (&dyn Remade, &dyn Recasting),
) -> Option<Expression> {
    let mut arguments = vec![value];
    for (from, to) in from.iter().zip(to) {
        arguments.push(part_closure((from, to), leaf, remade, function.crossing)?);
        if function.backs {
            arguments.push(part_closure((to, from), leaf, remade, Crossing::Moved)?);
        }
    }
    if function.recasts {
        for (from, to) in from.iter().zip(to) {
            arguments.push(Expression::Metatype(recaster(from, to, leaf, recasting)?));
        }
    }
    Some(Expression::name(&function.name).call(arguments))
}

/// A leaf no value is cast at: what a type's function makes of its parameters it is handed
/// closures for.
fn no_leaf(_: &SwiftType, _: &SwiftType) -> bool {
    false
}

impl Remade for Adts<'_, '_> {
    fn remade(
        &self,
        value: Expression,
        (from, to): (&SwiftType, &SwiftType),
        leaf: Leaf<'_>,
        crossing: Crossing,
    ) -> Option<Expression> {
        if let Some(made) = through_made(&self.through, value.clone(), (from, to), crossing) {
            return Some(made);
        }
        if let Some(object) = objects::crossed_object(
            self.codegen,
            self.place,
            value.clone(),
            (from, to),
            leaf,
            (self, self),
        ) {
            return Some(object);
        }
        let (path, from_arguments, to_arguments) = same_named(from, to)?;
        let function = self.function(path, crossing)?;
        called(
            &function,
            value,
            (from_arguments, to_arguments),
            leaf,
            (self, self),
        )
    }

    fn lent(&self, value: Expression, types: (&SwiftType, &SwiftType)) -> Option<Expression> {
        local::laid_lent(&self.laid, value, types)
    }
}

/// Where a type's function is written: each of its parameters is made one of the other, `From{n}`
/// of `To{n}` and back, by the closure of the function's it names, or by the recaster it names
/// where it is handed those, and any type of the crate's by its function.
struct Within<'adts, 'codegen, 'ir> {
    adts: &'adts Adts<'codegen, 'ir>,
    /// What each closure the function is handed makes of what, by its name.
    closures: Vec<(SwiftType, SwiftType, String)>,
    /// What each parameter is on either side, and the recaster the function names it by, where
    /// it is handed recasters.
    recasters: Vec<(SwiftType, SwiftType, SwiftType)>,
    /// How the value the function makes crosses.
    crossing: Crossing,
}

impl Remade for Within<'_, '_, '_> {
    fn remade(
        &self,
        value: Expression,
        (from, to): (&SwiftType, &SwiftType),
        leaf: Leaf<'_>,
        crossing: Crossing,
    ) -> Option<Expression> {
        if let Some((_, _, closure)) = self
            .closures
            .iter()
            .find(|(known_from, known_to, _)| known_from == from && known_to == to)
        {
            return Some(Expression::name(closure).call(vec![value]));
        }
        // A parameter the function has a recaster of is made by it either way.
        for (held, target, recaster) in &self.recasters {
            if held == from && target == to {
                return Some(recaster_crossing(recaster.clone(), value, false, crossing));
            }
            if held == to && target == from {
                return Some(recaster_crossing(recaster.clone(), value, true, crossing));
            }
        }
        if let Some(made) = through_made(&self.adts.through, value.clone(), (from, to), crossing) {
            return Some(made);
        }
        if let Some(object) = objects::crossed_object(
            self.adts.codegen,
            self.adts.place,
            value.clone(),
            (from, to),
            leaf,
            (self, self),
        ) {
            return Some(object);
        }
        let (path, from_arguments, to_arguments) = same_named(from, to)?;
        let function = self.adts.function(path, crossing)?;
        called(
            &function,
            value,
            (from_arguments, to_arguments),
            leaf,
            (self, self),
        )
    }
}

/// A type of the crate's whose function is being written: its shape, its path,
/// the names of its parameters, and what each of them is on the side it is made of and on the
/// other.
struct Recast<'ir> {
    shape: &'ir Fields,
    /// The projections the type holds, each a parameter it is generic at after its own.
    projections: &'ir [Type],
    path: Vec<String>,
    names: Vec<String>,
    from: Vec<SwiftType>,
    to: Vec<SwiftType>,
}

impl Recast<'_> {
    /// The type at `arguments`.
    fn at(&self, arguments: &[SwiftType]) -> SwiftType {
        SwiftType::Named {
            path: self.path.clone(),
            arguments: arguments.to_vec(),
        }
    }
}

impl Adts<'_, '_> {
    /// The function that makes the struct or enum of the crate's at `path` of the other side's,
    /// crossing as `crossing`, declared where it is not yet.
    fn function(&self, path: &[String], crossing: Crossing) -> Option<RecastFunction> {
        if let Some((_, recaster)) = self
            .declared
            .borrow()
            .iter()
            .find(|(known, function)| known.as_slice() == path && function.crossing == crossing)
        {
            return Some(recaster.clone());
        }
        let (adt, names) = self.codegen.adt_written(path)?;
        let shape = adt.fields()?;
        let made = match crossing {
            Crossing::Moved => "recast",
            Crossing::Placed => "place",
        };
        let function = RecastFunction {
            name: format!("{}_{made}_{}", self.prefix, path.join("_")),
            backs: crossing == Crossing::Placed || self.keeps_within(adt, &mut Vec::new()),
            recasts: self.holds_bounded(adt, &mut Vec::new()),
            crossing,
        };
        // Declared before its body, which calls it where the type holds itself.
        self.declared
            .borrow_mut()
            .push((path.to_vec(), function.clone()));
        let recast = Recast {
            shape,
            projections: &adt.projections,
            path: path.to_vec(),
            from: (0..names.len())
                .map(|position| SwiftType::named(&format!("From{position}"), &[]))
                .collect(),
            to: (0..names.len())
                .map(|position| SwiftType::named(&format!("To{position}"), &[]))
                .collect(),
            names,
        };
        let declared = if self.codegen.kept_destructor_impl(adt).is_some() {
            self.kept_functions(&function, &recast)?
        } else {
            let within = self.within(&recast, &function);
            let body = self.rebuilt(Expression::name("held"), &recast, &within, None)?;
            vec![declared_function(&function, &recast, None, body)]
        };
        self.functions
            .borrow_mut()
            .extend(declared.into_iter().map(Declaration::Function));
        Some(function)
    }

    /// Whether a value of `adt` keeps its destructor, or holds one of a type of the crate's that
    /// does, which a made value runs over a view that makes what it reads back.
    fn keeps_within(&self, adt: &Adt, visiting: &mut Vec<SymbolId>) -> bool {
        if self.codegen.kept_destructor_impl(adt).is_some() {
            return true;
        }
        if visiting.contains(&adt.symbol) {
            return false;
        }
        visiting.push(adt.symbol);
        let held = RefCell::new(Vec::new());
        for field in adt
            .fields()
            .iter()
            .flat_map(|shape| &shape.variants)
            .flat_map(|variant| &variant.fields)
        {
            field.ty.replaced(&|part| {
                if let Type::Adt(symbol, _, _) = part {
                    held.borrow_mut().push(*symbol);
                }
                None
            });
        }
        let index = &self.codegen.context.index;
        let found = held
            .take()
            .into_iter()
            .filter_map(|symbol| index.adt(symbol))
            .any(|inner| self.keeps_within(inner, visiting));
        visiting.pop();
        found
    }

    /// Where `recast`'s function `function` is written: handed `part{n}`, `back{n}` where it
    /// takes what makes its parameters back, and a recaster of each where it takes those.
    fn within(&self, recast: &Recast<'_>, function: &RecastFunction) -> Within<'_, '_, '_> {
        let mut closures = Vec::new();
        let mut recasters = Vec::new();
        for (position, (from, to)) in recast.from.iter().zip(&recast.to).enumerate() {
            closures.push((from.clone(), to.clone(), format!("part{position}")));
            if function.backs {
                closures.push((to.clone(), from.clone(), format!("back{position}")));
            }
            if function.recasts {
                recasters.push((
                    from.clone(),
                    to.clone(),
                    SwiftType::named(&recasting::recaster_generic(position), &[]),
                ));
            }
        }
        Within {
            adts: self,
            closures,
            recasters,
            crossing: function.crossing,
        }
    }

    /// What returns `held`, of `recast`'s type at its side's parameters, made again of each field
    /// recast toward the other's, keeping `kept` where the type keeps its destructor.
    fn rebuilt(
        &self,
        held: Expression,
        recast: &Recast<'_>,
        within: &Within<'_, '_, '_>,
        kept: Option<Expression>,
    ) -> Option<Vec<Statement>> {
        let to_type = recast.at(&recast.to);
        let mut arms = Vec::new();
        for variant in &recast.shape.variants {
            let mut fields = Vec::new();
            for (index, field) in variant.fields.iter().enumerate() {
                let declared = self.codegen.holding_projections(recast.projections, || {
                    self.codegen.swift_type(&field.ty, None)
                })?;
                let member = match recast.shape.kind {
                    AdtKind::Struct => field_name(field, index),
                    AdtKind::Enum => accessor(variant, index),
                };
                fields.push((
                    index,
                    recast_crossing(
                        held.clone().member(&member),
                        (
                            &substituted(&declared, &recast.names, &recast.from),
                            &substituted(&declared, &recast.names, &recast.to),
                        ),
                        &no_leaf,
                        within,
                        within.crossing,
                    )?,
                ));
            }
            let kept = kept.clone().map(|destructor| Argument {
                label: Some(KEPT_DESTRUCTOR.to_owned()),
                value: destructor,
            });
            arms.push(built(
                recast.shape.kind,
                variant,
                to_type.clone(),
                fields,
                kept,
            ));
        }
        arms_body(held, arms)
    }
}

/// The function `function.name` of `recast`'s type, generic at what each of its parameters is on
/// either side, handed `part{n}` that makes one of the other, `back{n}` where `function.backs`
/// says, a recaster of each where `function.recasts` says, and `kept`, the destructor what it
/// makes keeps, where it is handed that.
fn declared_function(
    function: &RecastFunction,
    recast: &Recast<'_>,
    kept: Option<Param>,
    body: Vec<Statement>,
) -> Function {
    let mut generics = Vec::new();
    let mut params = vec![Param {
        label: None,
        name: "held".to_owned(),
        ty: recast.at(&recast.from),
        inout: false,
        escaping: false,
    }];
    let closure = |name: String, from: &SwiftType, to: &SwiftType| Param {
        label: None,
        name,
        ty: SwiftType::Function {
            params: vec![from.clone()],
            throws: None,
            output: Box::new(to.clone()),
        },
        inout: false,
        escaping: true,
    };
    for (position, (from, to)) in recast.from.iter().zip(&recast.to).enumerate() {
        generics.push(Generic {
            name: format!("From{position}"),
            conforms: None,
        });
        generics.push(Generic {
            name: format!("To{position}"),
            conforms: None,
        });
        params.push(closure(format!("part{position}"), from, to));
        if function.backs {
            params.push(closure(format!("back{position}"), to, from));
        }
    }
    let mut requirements = Vec::new();
    if function.recasts {
        recaster_params(recast, &mut generics, &mut params, &mut requirements);
    }
    params.extend(kept);
    // A member of the module's namespace, which the types declared in it call by its name.
    Function {
        name: function.name.clone(),
        is_static: true,
        generics,
        params,
        throws: None,
        output: recast.at(&recast.to),
        requirements,
        body: Some(body),
    }
}
