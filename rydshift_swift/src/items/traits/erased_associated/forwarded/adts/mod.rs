//! A value of a struct or an enum of the crate's that a forwarding enum's requirement takes or
//! gives, of the protocol's associated types as the enum declares them on one side and as the
//! opened witness does on the other: made again of each of its fields as the other side's, as a
//! move of it moves each field, an enum's of the variant it is, by a function of the type's. One
//! that keeps its destructor keeps, made again, one that runs the original's over a view of
//! itself (`kept.rs`), and a trait object of the crate's crosses as the module's crossed conformer
//! of its trait (`objects.rs`).

mod kept;
mod objects;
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
use crate::items::recast::{Leaf, Remade, recast_through};
use crate::swift::{
    Argument, Declaration, Expression, Function, Generic, Param, Statement, Type as SwiftType,
};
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
    /// The function of each type declared so far, by the type's path.
    pub(super) declared: RefCell<Vec<(Vec<String>, Recaster)>>,
    pub(super) functions: RefCell<Vec<Declaration>>,
}

/// The function that makes a type of the crate's of the other side's, and whether it is handed
/// what makes each of the type's parameters back as well.
#[derive(Clone)]
pub(super) struct Recaster {
    name: String,
    backs: bool,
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

/// The closure that makes a value of `from` one of `to`, by `recast` through `remade`.
fn part_closure(
    from: &SwiftType,
    to: &SwiftType,
    leaf: Leaf<'_>,
    remade: &dyn Remade,
) -> Option<Expression> {
    Some(Expression::Closure {
        params: vec![("part".to_owned(), from.clone())],
        throws: None,
        output: to.clone(),
        body: vec![Statement::Return(Some(recast_through(
            Expression::name("part"),
            from,
            to,
            leaf,
            remade,
        )?))],
    })
}

/// A call of `recaster` with `value`, of a type whose parameters are `from` on its side and `to`
/// on the other, handed for each what makes one of the other, and back where it takes that.
fn called(
    recaster: &Recaster,
    value: Expression,
    (from, to): (&[SwiftType], &[SwiftType]),
    leaf: Leaf<'_>,
    remade: &dyn Remade,
) -> Option<Expression> {
    let mut arguments = vec![value];
    for (from, to) in from.iter().zip(to) {
        arguments.push(part_closure(from, to, leaf, remade)?);
        if recaster.backs {
            arguments.push(part_closure(to, from, leaf, remade)?);
        }
    }
    Some(Expression::name(&recaster.name).call(arguments))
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
        from: &SwiftType,
        to: &SwiftType,
        leaf: Leaf<'_>,
    ) -> Option<Expression> {
        if let Some(object) = objects::crossed_object(
            self.codegen,
            self.place,
            value.clone(),
            (from, to),
            leaf,
            self,
        ) {
            return Some(object);
        }
        let (path, from_arguments, to_arguments) = same_named(from, to)?;
        let recaster = self.function(path)?;
        called(&recaster, value, (from_arguments, to_arguments), leaf, self)
    }
}

/// Where a type's function is written: each of its parameters is made one of the other, `From{n}`
/// of `To{n}` and back, by the closure of the function's it names, and any type of the crate's by
/// its function.
struct Within<'adts, 'codegen, 'ir> {
    adts: &'adts Adts<'codegen, 'ir>,
    /// What each closure the function is handed makes of what, by its name.
    closures: Vec<(SwiftType, SwiftType, String)>,
}

impl Remade for Within<'_, '_, '_> {
    fn remade(
        &self,
        value: Expression,
        from: &SwiftType,
        to: &SwiftType,
        leaf: Leaf<'_>,
    ) -> Option<Expression> {
        if let Some((_, _, closure)) = self
            .closures
            .iter()
            .find(|(known_from, known_to, _)| known_from == from && known_to == to)
        {
            return Some(Expression::name(closure).call(vec![value]));
        }
        if let Some(object) = objects::crossed_object(
            self.adts.codegen,
            self.adts.place,
            value.clone(),
            (from, to),
            leaf,
            self,
        ) {
            return Some(object);
        }
        let (path, from_arguments, to_arguments) = same_named(from, to)?;
        let recaster = self.adts.function(path)?;
        called(&recaster, value, (from_arguments, to_arguments), leaf, self)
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
    /// declared where it is not yet.
    fn function(&self, path: &[String]) -> Option<Recaster> {
        if let Some((_, recaster)) = self
            .declared
            .borrow()
            .iter()
            .find(|(known, _)| known.as_slice() == path)
        {
            return Some(recaster.clone());
        }
        let (adt, names) = self.codegen.adt_written(path)?;
        let shape = adt.fields()?;
        let recaster = Recaster {
            name: format!("{}_recast_{}", self.prefix, path.join("_")),
            backs: self.keeps_within(adt, &mut Vec::new()),
        };
        // Declared before its body, which calls it where the type holds itself.
        self.declared
            .borrow_mut()
            .push((path.to_vec(), recaster.clone()));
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
            self.kept_functions(&recaster, &recast)?
        } else {
            let within = self.within(&recast, recaster.backs);
            let body = self.rebuilt(Expression::name("held"), &recast, &within, None)?;
            vec![declared_function(
                &recaster.name,
                &recast,
                recaster.backs,
                None,
                body,
            )]
        };
        self.functions
            .borrow_mut()
            .extend(declared.into_iter().map(Declaration::Function));
        Some(recaster)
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

    /// Where `recast`'s function is written: handed `part{n}`, and `back{n}` where it takes
    /// what makes its parameters back.
    fn within(&self, recast: &Recast<'_>, backs: bool) -> Within<'_, '_, '_> {
        let mut closures = Vec::new();
        for (position, (from, to)) in recast.from.iter().zip(&recast.to).enumerate() {
            closures.push((from.clone(), to.clone(), format!("part{position}")));
            if backs {
                closures.push((to.clone(), from.clone(), format!("back{position}")));
            }
        }
        Within {
            adts: self,
            closures,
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
                    recast_through(
                        held.clone().member(&member),
                        &substituted(&declared, &recast.names, &recast.from),
                        &substituted(&declared, &recast.names, &recast.to),
                        &no_leaf,
                        within,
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

/// The function `name` of `recast`'s type, generic at what each of its parameters is on either
/// side, handed `part{n}` that makes one of the other and `back{n}` where `backs` says, and
/// `kept`, the destructor what it makes keeps, where it is handed that.
fn declared_function(
    name: &str,
    recast: &Recast<'_>,
    backs: bool,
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
        if backs {
            params.push(closure(format!("back{position}"), to, from));
        }
    }
    params.extend(kept);
    Function {
        name: name.to_owned(),
        is_static: false,
        generics,
        params,
        throws: None,
        output: recast.at(&recast.to),
        requirements: Vec::new(),
        body: Some(body),
    }
}
