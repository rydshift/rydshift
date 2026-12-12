//! Drop glue handed to generic items. A generic item cannot know what dropping a value of one
//! of its type parameters does, so whoever names the type hands it that type's glue.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, Statement};
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{
    GenericArgument, GenericParamId, GenericParamKind, Generics, TraitRef,
};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{AssociatedTypeId, Type};

use super::TsCodegen;
use crate::expressions::properties::is_inert;
use crate::js::Param as JsParam;
use crate::names::Positional;
use crate::naming::associated_drop_member;
use crate::runtime::RuntimeValue;
use crate::runtime::records::HasherForwarding;
use crate::runtime::records::RecordParameter;
use crate::runtime::types::RuntimeType;
use crate::types::held_as_runtime_hasher;

/// The type parameters of an item, its parent's first, and whether each is handed glue: one
/// that may have some is.
fn type_parameters<'g>(
    parent: Option<&'g Generics>,
    own: &'g Generics,
) -> impl Iterator<Item = (&'g GenericParamId, bool)> {
    parent
        .into_iter()
        .flat_map(|generics| &generics.params)
        .chain(&own.params)
        .filter(|param| matches!(param.kind, GenericParamKind::Type))
        .map(|param| (&param.id, param.may_need_drop))
}

/// Whether the record of a bound by `trait_id` carries the drop glue of the trait's associated
/// types: the record of a trait of the crate, and of a standard trait whose methods hand out
/// a value of one.
pub(crate) fn carries_associated_glue(trait_id: TraitId) -> bool {
    match trait_id {
        TraitId::User(_)
        | TraitId::Std(
            StdTrait::Iterator
            | StdTrait::IntoIterator
            | StdTrait::Future
            | StdTrait::Binary(_)
            | StdTrait::Unary(_)
            | StdTrait::Index
            | StdTrait::SliceIndex
            | StdTrait::FromStr
            | StdTrait::ToOwned
            | StdTrait::BuildHasher
            | StdTrait::Deref,
        ) => true,
        TraitId::Std(
            StdTrait::Copy
            | StdTrait::From
            | StdTrait::Clone
            | StdTrait::PartialEq
            | StdTrait::PartialOrd
            | StdTrait::Ord
            | StdTrait::Hash
            | StdTrait::Default
            | StdTrait::Assign(_)
            | StdTrait::Fmt(_)
            | StdTrait::Eq
            | StdTrait::Hasher
            | StdTrait::FmtWrite
            | StdTrait::IoWrite
            | StdTrait::IoRead
            | StdTrait::BufRead
            | StdTrait::Seek
            | StdTrait::StructuralPartialEq
            | StdTrait::TrivialClone
            | StdTrait::Freeze
            | StdTrait::Tuple
            | StdTrait::FusedIterator
            | StdTrait::TrustedLen
            | StdTrait::Sized
            | StdTrait::MetaSized
            | StdTrait::Send
            | StdTrait::UnwindSafe
            | StdTrait::RefUnwindSafe
            | StdTrait::Sync
            | StdTrait::Unpin
            | StdTrait::ConstParamTy
            | StdTrait::DerefPure
            | StdTrait::AtomicPrimitive
            | StdTrait::Termination
            | StdTrait::Any
            | StdTrait::DerefMut
            | StdTrait::IndexMut
            | StdTrait::Into
            | StdTrait::TryFrom
            | StdTrait::TryInto
            | StdTrait::FromIterator
            | StdTrait::Drop
            | StdTrait::Try
            | StdTrait::FromResidual
            | StdTrait::Residual
            | StdTrait::Fn
            | StdTrait::FnMut
            | StdTrait::FnOnce
            | StdTrait::Error
            | StdTrait::Destruct
            | StdTrait::View(_)
            | StdTrait::ToString
            | StdTrait::DoubleEndedIterator
            | StdTrait::ExactSizeIterator
            | StdTrait::Sum
            | StdTrait::Product
            | StdTrait::Extend
            | StdTrait::RangeBounds,
        ) => false,
    }
}

/// The type parameters an item is handed glue for.
fn glue_parameters<'g>(
    parent: Option<&'g Generics>,
    own: &'g Generics,
) -> impl Iterator<Item = &'g GenericParamId> {
    type_parameters(parent, own)
        .filter(|(_, handed)| *handed)
        .map(|(parameter, _)| parameter)
}

impl<'a> TsCodegen<'_, 'a> {
    /// The glue parameters of an item, bound for the body that follows. They come last and are
    /// optional, so a caller with no glue to hand over passes nothing.
    pub(crate) fn bind_parameter_glue(
        &self,
        parent: Option<&Generics>,
        own: &Generics,
    ) -> Vec<JsParam<'a>> {
        self.parameter_glue.borrow_mut().clear();
        glue_parameters(parent, own)
            .enumerate()
            .map(|(index, parameter)| {
                let name = Positional::Drop.name(index);
                let ty = Type::Parameter(parameter.clone());
                self.parameter_glue
                    .borrow_mut()
                    .insert(ty.clone(), name.clone());
                if self.hasher_parameter(&ty, parent, own) {
                    self.hasher_glue_parameter(name)
                } else {
                    self.glue_parameter(name, &ty)
                }
            })
            .collect()
    }

    /// The glue this code holds for `ty`, a type parameter or an associated type: the
    /// parameter it was handed for it, or the member the record of the bound that defines the
    /// associated type carries. None where it holds none.
    pub(crate) fn held_glue(&self, ty: &Type) -> Option<JsExpression<'a>> {
        if let Some(name) = self.parameter_glue.borrow().get(ty) {
            return Some(self.js.ident(name));
        }
        let Type::Projection {
            trait_ref,
            associated,
        } = ty
        else {
            return None;
        };
        if !carries_associated_glue(trait_ref.trait_id) {
            return None;
        }
        let record = self.bound_record(&self.projected_bound(ty)?)?;
        let member = self.associated_drop_member_name(associated)?;
        let glue = self.js.member(record, &member);
        // The record makes the glue of a type generic over parameters of its own of the glue
        // of the types the projection gives them, and of its constants.
        let family = self
            .index
            .user_trait(trait_ref.trait_id)
            .and_then(|trait_item| {
                trait_item
                    .associated_types
                    .iter()
                    .find(|declared| declared.id == *associated)
            })
            .filter(|declared| declared.has_own_generics);
        if let Some(family) = family {
            let span = self.symbol_span(self.item.get()?)?;
            let own = trait_ref
                .arguments
                .len()
                .saturating_sub(family.own_params.len());
            let mut arguments: Vec<_> = trait_ref
                .arguments
                .iter()
                .skip(own)
                .filter_map(|argument| match argument {
                    GenericArgument::Const(constant) => Some(self.const_argument(constant, span)),
                    GenericArgument::Type(_) => None,
                })
                .collect();
            arguments.extend(self.own_arguments(ty).iter().map(|argument| {
                self.drop_function(argument)
                    .unwrap_or_else(|| self.js.undefined())
            }));
            return Some(self.js.optional_call(glue, arguments));
        }
        Some(glue)
    }

    /// The record this code holds for `bound`: the dictionary it was handed for a bound of
    /// its item, the member that dictionary keeps for a supertrait, or the member that the
    /// record of another bound keeps for a bound declared on one of its trait's associated
    /// types.
    fn bound_record(&self, bound: &TraitRef) -> Option<JsExpression<'a>> {
        let dictionary = |index: usize| {
            self.proof_dictionaries
                .borrow()
                .get(&index)
                .map(|dictionary| dictionary.name.clone())
        };
        let bounds = self.bounds.borrow().clone();
        if let Some(name) = bounds
            .iter()
            .position(|candidate| candidate == bound)
            .and_then(dictionary)
        {
            return Some(self.js.ident(&name));
        }
        // The bounds are those of the item being generated, which says where a defect is.
        for (index, candidate) in bounds.iter().enumerate() {
            if let (Some(path), Some(name)) =
                (self.supertrait_path(candidate, bound), dictionary(index))
            {
                let span = self.symbol_span(self.item.get()?)?;
                let record = self.js.ident(&name);
                return self.supertrait_record(record, candidate.trait_id, &path, span);
            }
        }
        let Type::Projection {
            trait_ref: outer,
            associated,
        } = &bound.self_ty
        else {
            return None;
        };
        let declared = self
            .index
            .user_trait(outer.trait_id)?
            .associated_types
            .iter()
            .find(|declared| declared.id == *associated)?;
        // A record of a type generic over parameters of its own is made of records of theirs,
        // and of the layouts and codecs its impl's proofs need of them, which only a proof of the
        // use hands.
        if self.associated_member_handed(declared) {
            return None;
        }
        let position = declared
            .bounds
            .iter()
            .position(|declared| declared.trait_id == bound.trait_id)?;
        let member = self.associated_bound_member_name(associated, position)?;
        Some(self.js.member(self.bound_record(outer)?, &member))
    }

    /// The member of a trait's record that holds the drop glue of `associated`.
    pub(crate) fn associated_drop_member_name(
        &self,
        associated: &AssociatedTypeId,
    ) -> Option<String> {
        Some(associated_drop_member(match associated {
            AssociatedTypeId::User(symbol) => self.krate.symbols.get(*symbol)?.name.as_str(),
            AssociatedTypeId::Std(associated) => associated.as_str(),
        }))
    }

    /// A parameter that takes the glue of `ty`.
    pub(crate) fn glue_parameter(&self, name: String, ty: &Type) -> JsParam<'a> {
        let glue = self.js.ty_function(
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.compile_type(ty)),
                optional: false,
            }],
            self.js.ty_void(),
        );
        JsParam {
            name,
            ty: Some(glue),
            optional: true,
        }
    }

    /// `glue`, of the hasher `ty`, as glue of the runtime's hasher generic code holds it as: of
    /// the hasher the runtime's wraps.
    pub(crate) fn hasher_glue(&self, glue: JsExpression<'a>, ty: &Type) -> JsExpression<'a> {
        // Glue of a type this code holds as the runtime's hasher already takes one.
        if self.held_hasher(ty) {
            return glue;
        }
        let value = RecordParameter::Value.as_str();
        let original = self.js.call_typed(
            self.runtime_member(RuntimeValue::Hasher, HasherForwarding::Original.as_str()),
            vec![self.compile_type(ty)],
            [self.js.ident(value)],
        );
        self.js.typed_arrow_expr(
            &[],
            vec![JsParam {
                name: value.to_string(),
                ty: Some(self.runtime_type(RuntimeType::Hasher)),
                optional: false,
            }],
            Some(self.js.ty_void()),
            // Glue handed for a parameter may be absent, where the type has none.
            self.js.optional_call(glue, [original]),
        )
    }

    /// Whether the code being written holds `ty` as the runtime's hasher: a parameter its bounds
    /// bound by `Hasher`, or the hasher a `BuildHasher` makes where no equality fixes it.
    fn held_hasher(&self, ty: &Type) -> bool {
        if held_as_runtime_hasher(ty) {
            return !self.projections.contains(ty);
        }
        matches!(ty, Type::Parameter(_))
            && self.bounds.borrow().iter().any(|bound| {
                bound.self_ty == *ty && bound.trait_id == TraitId::Std(StdTrait::Hasher)
            })
    }

    /// A glue parameter for a type parameter represented by the runtime's hasher.
    pub(crate) fn hasher_glue_parameter(&self, name: String) -> JsParam<'a> {
        let glue = self.js.ty_function(
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.runtime_type(RuntimeType::Hasher)),
                optional: false,
            }],
            self.js.ty_void(),
        );
        JsParam {
            name,
            ty: Some(glue),
            optional: true,
        }
    }

    /// What a record's member hands the function of `parent` it forwards to: for each of the
    /// parent's type parameters what `parent_glue` gives, and for each of the function's own
    /// what `own_glue` gives.
    pub(crate) fn forwarded_glue(
        &self,
        parent: &Generics,
        own: &Generics,
        parent_glue: impl Fn(&GenericParamId) -> Option<JsExpression<'a>>,
        own_glue: impl Fn(&GenericParamId) -> Option<JsExpression<'a>>,
    ) -> Vec<JsExpression<'a>> {
        let glue = glue_parameters(Some(parent), own)
            .map(|parameter| {
                if own.params.iter().any(|param| param.id == *parameter) {
                    own_glue(parameter)
                } else {
                    parent_glue(parameter)
                }
            })
            .collect();
        self.trailing_optional(glue)
    }

    /// The number of glue parameters an item with these generics takes.
    pub(crate) fn glue_parameter_count(generics: &Generics) -> usize {
        glue_parameters(None, generics).count()
    }

    /// The glue a method is handed for its own type parameters, where `arguments` are the
    /// type arguments of `parent` and then its own.
    pub(crate) fn own_glue_arguments(
        &self,
        parent: &Generics,
        own: &Generics,
        arguments: &[Type],
    ) -> Vec<JsExpression<'a>> {
        let inherited = type_parameters(None, parent).count();
        let glue = type_parameters(None, own)
            .zip(arguments.iter().skip(inherited))
            .filter(|((_, handed), _)| *handed)
            .map(|(_, argument)| self.drop_function(argument))
            .collect();
        self.trailing_optional(glue)
    }

    /// The glue an item is handed for `arguments`, its type arguments in the order of its type
    /// parameters. Trailing ones with no glue are left out.
    pub(crate) fn glue_arguments(
        &self,
        parent: Option<&Generics>,
        own: &Generics,
        arguments: &[Type],
    ) -> Vec<JsExpression<'a>> {
        self.glue_arguments_with(parent, own, arguments, &|_, _, glue| glue)
    }

    /// The same, each made what `adapted` makes of it given its parameter and argument.
    pub(crate) fn glue_arguments_with(
        &self,
        parent: Option<&Generics>,
        own: &Generics,
        arguments: &[Type],
        adapted: &dyn Fn(&GenericParamId, &Type, JsExpression<'a>) -> JsExpression<'a>,
    ) -> Vec<JsExpression<'a>> {
        let glue = type_parameters(parent, own)
            .zip(arguments)
            .filter(|((_, handed), _)| *handed)
            .map(|((parameter, _), argument)| {
                self.drop_function(argument).map(|glue| {
                    let parameter_ty = Type::Parameter(parameter.clone());
                    let glue = if self.hasher_parameter(&parameter_ty, parent, own) {
                        self.hasher_glue(glue, argument)
                    } else {
                        glue
                    };
                    adapted(parameter, argument, glue)
                })
            })
            .collect();
        self.trailing_optional(glue)
    }

    /// `values` as arguments for optional parameters: the trailing absent ones left out, and
    /// one in between written as `undefined`.
    pub(crate) fn trailing_optional(
        &self,
        mut values: Vec<Option<JsExpression<'a>>>,
    ) -> Vec<JsExpression<'a>> {
        while values.last().is_some_and(Option::is_none) {
            values.pop();
        }
        values
            .into_iter()
            .map(|value| value.unwrap_or_else(|| self.js.undefined()))
            .collect()
    }

    /// Drops `value`, of a type parameter or an associated type, through the glue this code
    /// holds for it, when there is some. None where it holds none.
    pub(crate) fn held_drop(&self, ty: &Type, value: JsExpression<'a>) -> Option<Statement<'a>> {
        let js = &self.js;
        let mut statements = Vec::new();
        // Glue a record makes, of a type generic over parameters of its own, is made once, and
        // TypeScript narrows only a name it is held by.
        let glue = self.held_glue(ty)?;
        let made = matches!(
            glue,
            JsExpression::CallExpression(_) | JsExpression::ChainExpression(_)
        )
        .then(|| {
            let made = self.temp("glue");
            statements.push(js.let_decl(&made, None, Some(glue), true));
            made
        });
        let read = || match &made {
            Some(made) => Some(js.ident(made)),
            None => self.held_glue(ty),
        };
        let handed = js.binary(read()?, BinaryOperator::StrictInequality, js.undefined());
        // What makes the value runs whether or not the type has glue to drop it.
        let dropped = if is_inert(&value) {
            value
        } else {
            let held = self.temp("dropped");
            statements.push(js.let_decl(&held, None, Some(value), true));
            js.ident(&held)
        };
        let drop = js.call(read()?, [dropped]);
        statements.push(js.if_stmt(handed, vec![js.expr_stmt(drop)], None));
        if statements.len() == 1 {
            return statements.pop();
        }
        Some(js.block(statements))
    }
}
