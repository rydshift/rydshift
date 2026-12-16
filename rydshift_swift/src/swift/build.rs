//! What makes the syntax tree's types, expressions and arguments, and what is asked of a type and
//! of a statement.

use super::{Argument, Expression, Literal, Statement, Thrown, Type};

impl Type {
    /// Whether an opaque type is in this one, which Swift infers where a value is bound and names
    /// only as what a declaration gives.
    pub fn holds_opaque(&self) -> bool {
        match self {
            Type::Opaque(_) => true,
            Type::Named { arguments, .. } => arguments.iter().any(Type::holds_opaque),
            Type::Tuple(parts) => parts.iter().any(Type::holds_opaque),
            Type::Metatype(base) | Type::Existential(base) => base.holds_opaque(),
            Type::Function { params, output, .. } => {
                params.iter().any(Type::holds_opaque) || output.holds_opaque()
            }
            Type::Member {
                base, arguments, ..
            } => base.holds_opaque() || arguments.iter().any(Type::holds_opaque),
            Type::Conforming | Type::Any => false,
        }
    }

    /// This type as an expression names it, each opaque type in it left to Swift to infer: from the
    /// value the type is of, where one is handed beside it.
    pub fn inferred(&self) -> Type {
        let each = |types: &[Type]| types.iter().map(Type::inferred).collect();
        match self {
            Type::Opaque(_) => Type::named("_", &[]),
            Type::Named { path, arguments } => Type::Named {
                path: path.clone(),
                arguments: each(arguments),
            },
            Type::Tuple(parts) => Type::Tuple(each(parts)),
            Type::Metatype(base) => Type::Metatype(Box::new(base.inferred())),
            Type::Function {
                params,
                throws,
                output,
            } => Type::Function {
                params: each(params),
                throws: throws.clone(),
                output: Box::new(output.inferred()),
            },
            Type::Member {
                base,
                name,
                arguments,
            } => Type::Member {
                base: Box::new(base.inferred()),
                name: name.clone(),
                arguments: each(arguments),
            },
            Type::Conforming | Type::Any | Type::Existential(_) => self.clone(),
        }
    }

    /// This type with each generic parameter named first of a pair in `names` named second.
    pub fn renamed(&self, names: &[(String, String)]) -> Type {
        let each = |types: &[Type]| types.iter().map(|ty| ty.renamed(names)).collect();
        match self {
            Type::Named { path, arguments } => Type::Named {
                path: path
                    .iter()
                    .enumerate()
                    .map(|(position, segment)| {
                        names
                            .iter()
                            .find(|(from, _)| position == 0 && from == segment)
                            .map_or_else(|| segment.clone(), |(_, to)| to.clone())
                    })
                    .collect(),
                arguments: each(arguments),
            },
            Type::Tuple(parts) => Type::Tuple(each(parts)),
            Type::Metatype(base) => Type::Metatype(Box::new(base.renamed(names))),
            Type::Existential(base) => Type::Existential(Box::new(base.renamed(names))),
            Type::Opaque(protocols) => Type::Opaque(each(protocols)),
            Type::Function {
                params,
                throws,
                output,
            } => Type::Function {
                params: each(params),
                throws: throws
                    .as_ref()
                    .map(|thrown| Box::new(thrown.renamed(names))),
                output: Box::new(output.renamed(names)),
            },
            Type::Member {
                base,
                name,
                arguments,
            } => Type::Member {
                base: Box::new(base.renamed(names)),
                name: name.clone(),
                arguments: each(arguments),
            },
            Type::Conforming => Type::Conforming,
            Type::Any => Type::Any,
        }
    }

    /// This type with each generic parameter or alias named first of a pair in `types`, taking no
    /// arguments, the type second.
    pub fn substituted(&self, types: &[(String, Type)]) -> Type {
        let each = |parts: &[Type]| parts.iter().map(|ty| ty.substituted(types)).collect();
        match self {
            Type::Named { path, arguments } => match (path.as_slice(), arguments.is_empty()) {
                ([name], true)
                    if let Some((_, ty)) = types.iter().find(|(from, _)| from == name) =>
                {
                    ty.clone()
                }
                _ => Type::Named {
                    path: path.clone(),
                    arguments: each(arguments),
                },
            },
            Type::Tuple(parts) => Type::Tuple(each(parts)),
            Type::Metatype(base) => Type::Metatype(Box::new(base.substituted(types))),
            Type::Existential(base) => Type::Existential(Box::new(base.substituted(types))),
            Type::Opaque(protocols) => Type::Opaque(each(protocols)),
            Type::Function {
                params,
                throws,
                output,
            } => Type::Function {
                params: each(params),
                throws: throws
                    .as_ref()
                    .map(|thrown| Box::new(thrown.substituted(types))),
                output: Box::new(output.substituted(types)),
            },
            Type::Member {
                base,
                name,
                arguments,
            } => Type::Member {
                base: Box::new(base.substituted(types)),
                name: name.clone(),
                arguments: each(arguments),
            },
            Type::Conforming => Type::Conforming,
            Type::Any => Type::Any,
        }
    }

    /// This type with each member of `Self` named first of a pair in `names` named second.
    pub fn self_members_renamed(&self, names: &[(String, String)]) -> Type {
        let each = |types: &[Type]| {
            types
                .iter()
                .map(|ty| ty.self_members_renamed(names))
                .collect()
        };
        match self {
            Type::Member {
                base,
                name,
                arguments,
            } => Type::Member {
                name: names
                    .iter()
                    .find(|(from, _)| matches!(**base, Type::Conforming) && from == name)
                    .map_or_else(|| name.clone(), |(_, to)| to.clone()),
                base: Box::new(base.self_members_renamed(names)),
                arguments: each(arguments),
            },
            Type::Named { path, arguments } => Type::Named {
                path: path.clone(),
                arguments: each(arguments),
            },
            Type::Tuple(parts) => Type::Tuple(each(parts)),
            Type::Metatype(base) => Type::Metatype(Box::new(base.self_members_renamed(names))),
            Type::Existential(base) => {
                Type::Existential(Box::new(base.self_members_renamed(names)))
            }
            Type::Opaque(protocols) => Type::Opaque(each(protocols)),
            Type::Function {
                params,
                throws,
                output,
            } => Type::Function {
                params: each(params),
                throws: throws
                    .as_ref()
                    .map(|thrown| Box::new(thrown.self_members_renamed(names))),
                output: Box::new(output.self_members_renamed(names)),
            },
            Type::Conforming => Type::Conforming,
            Type::Any => Type::Any,
        }
    }

    /// This type with each `Self` in it `witness`.
    pub fn conforming_as(&self, witness: &Type) -> Type {
        let each = |parts: &[Type]| parts.iter().map(|ty| ty.conforming_as(witness)).collect();
        match self {
            Type::Conforming => witness.clone(),
            Type::Named { path, arguments } => Type::Named {
                path: path.clone(),
                arguments: each(arguments),
            },
            Type::Tuple(parts) => Type::Tuple(each(parts)),
            Type::Metatype(base) => Type::Metatype(Box::new(base.conforming_as(witness))),
            Type::Existential(base) => Type::Existential(Box::new(base.conforming_as(witness))),
            Type::Opaque(protocols) => Type::Opaque(each(protocols)),
            Type::Function {
                params,
                throws,
                output,
            } => Type::Function {
                params: each(params),
                throws: throws
                    .as_ref()
                    .map(|thrown| Box::new(thrown.conforming_as(witness))),
                output: Box::new(output.conforming_as(witness)),
            },
            Type::Member {
                base,
                name,
                arguments,
            } => Type::Member {
                base: Box::new(base.conforming_as(witness)),
                name: name.clone(),
                arguments: each(arguments),
            },
            Type::Any => Type::Any,
        }
    }

    /// The type `root.members`, which takes no arguments.
    pub fn named(root: &str, members: &[&str]) -> Type {
        Type::Named {
            path: std::iter::once(root)
                .chain(members.iter().copied())
                .map(str::to_owned)
                .collect(),
            arguments: Vec::new(),
        }
    }

    /// The type `name` declared in `self`, with `arguments`.
    pub fn member(self, name: &str, arguments: Vec<Type>) -> Type {
        Type::Member {
            base: Box::new(self),
            name: name.to_owned(),
            arguments,
        }
    }

    /// `()`.
    pub fn unit() -> Type {
        Type::Tuple(Vec::new())
    }
}

impl Expression {
    pub fn name(name: &str) -> Expression {
        Expression::Name(name.to_owned())
    }

    /// The member `member` of `self`.
    pub fn member(self, member: &str) -> Expression {
        Expression::Member(Box::new(self), member.to_owned())
    }

    /// A call of `self` with `arguments`, each labelled or not.
    pub fn call_with(self, arguments: Vec<Argument>) -> Expression {
        Expression::Call {
            callee: Box::new(self),
            arguments,
        }
    }

    /// A call of `self` with `arguments`, none of them labelled.
    pub fn call(self, arguments: Vec<Expression>) -> Expression {
        Expression::Call {
            callee: Box::new(self),
            arguments: arguments.into_iter().map(Argument::unlabelled).collect(),
        }
    }

    /// A call of `self` with one argument, labelled `label`.
    pub fn call_labelled(self, label: &str, value: Expression) -> Expression {
        Expression::Call {
            callee: Box::new(self),
            arguments: vec![Argument {
                label: Some(label.to_owned()),
                value,
            }],
        }
    }

    /// Whether computing this calls anything: a closure in it calls what it holds only once it is
    /// called itself.
    pub fn calls(&self) -> bool {
        let any = |parts: &[Expression]| parts.iter().any(Expression::calls);
        match self {
            Expression::Call { .. } | Expression::Try { .. } | Expression::Await(_) => true,
            Expression::Member(base, _)
            | Expression::Forced(base)
            | Expression::InOut(base)
            | Expression::Whole(base)
            | Expression::Contextual(base)
            | Expression::Cast { value: base, .. }
            | Expression::FunctionValue { value: base, .. }
            | Expression::Prefix { operand: base, .. } => base.calls(),
            Expression::Binary { lhs, rhs, .. }
            | Expression::Subscript {
                base: lhs,
                index: rhs,
            } => lhs.calls() || rhs.calls(),
            Expression::Indexed { base, arguments } => {
                base.calls() || arguments.iter().any(|argument| argument.value.calls())
            }
            Expression::Tuple(parts) | Expression::Array(parts) => any(parts),
            Expression::Name(_)
            | Expression::Literal(_)
            | Expression::TypeName(_)
            | Expression::Implicit(_)
            | Expression::SelfValue
            | Expression::SuperInit
            | Expression::Metatype(_)
            | Expression::Typed { .. }
            | Expression::Closure { .. }
            | Expression::Asynchronous { .. } => false,
        }
    }

    /// Whether this nests more than `limit` expressions one in another: a closure in it is code
    /// of its own.
    pub fn nests_past(&self, limit: usize) -> bool {
        let Some(limit) = limit.checked_sub(1) else {
            return true;
        };
        match self {
            Expression::Try { value: base, .. }
            | Expression::Member(base, _)
            | Expression::Await(base)
            | Expression::Forced(base)
            | Expression::InOut(base)
            | Expression::Whole(base)
            | Expression::Contextual(base)
            | Expression::Cast { value: base, .. }
            | Expression::FunctionValue { value: base, .. }
            | Expression::Prefix { operand: base, .. } => base.nests_past(limit),
            Expression::Binary { lhs, rhs, .. }
            | Expression::Subscript {
                base: lhs,
                index: rhs,
            } => lhs.nests_past(limit) || rhs.nests_past(limit),
            Expression::Call {
                callee: base,
                arguments,
            }
            | Expression::Indexed { base, arguments } => {
                base.nests_past(limit)
                    || arguments
                        .iter()
                        .any(|argument| argument.value.nests_past(limit))
            }
            Expression::Tuple(parts) | Expression::Array(parts) => {
                parts.iter().any(|part| part.nests_past(limit))
            }
            Expression::Name(_)
            | Expression::Literal(_)
            | Expression::TypeName(_)
            | Expression::Implicit(_)
            | Expression::SelfValue
            | Expression::SuperInit
            | Expression::Metatype(_)
            | Expression::Typed { .. }
            | Expression::Closure { .. }
            | Expression::Asynchronous { .. } => false,
        }
    }

    /// `try self`, of what throws a panic.
    pub fn tried(self) -> Expression {
        self.tried_as(Thrown::Panic)
    }

    /// `try self`, of what throws as `thrown` says.
    pub fn tried_as(self, thrown: Thrown) -> Expression {
        Expression::Try {
            thrown,
            value: Box::new(self),
        }
    }

    /// The closure this is, written where it is handed.
    pub fn contextual(self) -> Expression {
        Expression::Contextual(Box::new(self))
    }

    /// `index`, a position or a count, as a Swift `Int`. No platform's `usize` is wider than
    /// 128 bits, so its magnitude always fits.
    pub fn index(index: usize) -> Expression {
        Expression::Typed {
            literal: Literal::Integer {
                magnitude: u128::try_from(index).unwrap_or(u128::MAX),
                negative: false,
            },
            ty: Type::named("Swift", &["Int"]),
        }
    }

    /// What `path` names, from its first part: `crate.shapes.describe`. None for an empty path.
    pub fn qualified(path: &[String]) -> Option<Expression> {
        let (root, members) = path.split_first()?;
        Some(
            members
                .iter()
                .fold(Expression::name(root), |expression, member| {
                    expression.member(member)
                }),
        )
    }

    /// `root` and its members `members` as an expression: `RydshiftMirror.Io.print`.
    pub fn path(root: &str, members: &[&str]) -> Expression {
        members
            .iter()
            .fold(Expression::name(root), |expression, member| {
                expression.member(member)
            })
    }
}

impl Statement {
    /// Whether the statement declares a name in the scope it is in.
    pub fn declares(&self) -> bool {
        match self {
            Statement::Let { .. } | Statement::Var { .. } => true,
            Statement::Expression(_)
            | Statement::Assign { .. }
            | Statement::Return(_)
            | Statement::Throw(_)
            | Statement::If { .. }
            | Statement::Switch { .. }
            | Statement::Loop { .. }
            | Statement::ForIn { .. }
            | Statement::WhileLet { .. }
            | Statement::Break(_)
            | Statement::Continue(_)
            | Statement::IfCase { .. }
            | Statement::IfAvailable { .. }
            | Statement::Do { .. }
            | Statement::Defer(_)
            | Statement::Suspend { .. } => false,
            Statement::Local(_) => true,
        }
    }
}

impl Argument {
    pub fn unlabelled(value: Expression) -> Argument {
        Argument { label: None, value }
    }
}
