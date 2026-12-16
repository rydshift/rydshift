//! Where an adapter is written into the function it is of: the body the crate has is kept in a
//! branch no program takes, where what it needs is found and nothing of it is translated, and the
//! call of the island function follows it.

use rustc_hir as hir;
use rustc_hir::def_id::LocalDefId;
use rustc_hir::intravisit::{Visitor, walk_ty};
use rustc_middle::ty::TyCtxt;
use rustc_span::{BytePos, DesugaringKind, Span};
use rydshift_ir::island::adapters::{Place, SourceEdit};
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::shim::values::{MODULE, ORIGINAL, ORIGINAL_ASYNC};

use super::super::super::super::home::file_of;
use super::constant::const_body_edits;
use super::convert::CORE;
use crate::resolve::Resolver;

/// A parameter of a function as the code in its body's place names it.
pub(super) struct Parameter {
    pub(super) name: String,
    /// Where the pattern it is taken apart by is, where it has one.
    pub(super) pattern: Option<Span>,
}

/// What `span` is in the source, or why nothing can be written there.
pub(super) fn source(tcx: TyCtxt<'_>, span: Span) -> Result<String, CannotCross> {
    if span.from_expansion() {
        return Err(CannotCross::AdaptedBody);
    }
    tcx.sess
        .source_map()
        .span_to_snippet(span)
        .ok()
        .ok_or(CannotCross::AdaptedBody)
}

/// What `span` is in the source on one line, so that what it is written into moves no other, or why
/// it cannot be: a comment ends with its line.
pub(super) fn one_line(tcx: TyCtxt<'_>, span: Span) -> Result<String, CannotCross> {
    let written = source(tcx, span)?;
    if written.contains('\n') && written.contains("//") {
        return Err(CannotCross::AdaptedBody);
    }
    Ok(written.replace('\n', " "))
}

/// The parameters of `def`: one with a name of its own by it, and each other, which is taken apart
/// or ignored, by a name that is given it.
pub(super) fn parameters(tcx: TyCtxt<'_>, def: LocalDefId) -> Result<Vec<Parameter>, CannotCross> {
    let body = tcx.hir_body_owned_by(def);
    // An `async fn` takes its parameters apart in the future it makes, so its own are names the
    // compiler gives.
    if tcx.asyncness(def).is_async() {
        return async_parameters(tcx, body);
    }
    Ok(body
        .params
        .iter()
        .enumerate()
        .map(|(index, parameter)| of_pattern(index, parameter.pat))
        .collect())
}

/// What the pattern `pattern` of the parameter at `index` names.
fn of_pattern(index: usize, pattern: &hir::Pat<'_>) -> Parameter {
    match pattern.kind {
        hir::PatKind::Binding(hir::BindingMode(hir::ByRef::No, _), _, name, None) => Parameter {
            name: name.to_string(),
            pattern: None,
        },
        _ => Parameter {
            name: format!("__rydshift_param{index}"),
            pattern: Some(pattern.span),
        },
    }
}

/// What an `async fn` whose body is `body` is written as by the compiler: the statements that bind
/// its parameters within the future it makes, and the body its source has.
fn async_parts<'hir>(
    tcx: TyCtxt<'hir>,
    body: &hir::Body<'hir>,
) -> Result<(&'hir [hir::Stmt<'hir>], Span), CannotCross> {
    let hir::ExprKind::Closure(closure) = body.value.peel_blocks().kind else {
        return Err(CannotCross::AdaptedBody);
    };
    let hir::ExprKind::Block(block, _) = tcx.hir_body(closure.body).value.kind else {
        return Err(CannotCross::AdaptedBody);
    };
    let written = block.expr.map(|last| last.peel_drop_temps().span);
    Ok((block.stmts, written.ok_or(CannotCross::AdaptedBody)?))
}

/// The parameters of an `async fn` whose body is `body`. The future binds each to its pattern
/// first, in order, and one whose pattern is no name to a name of the compiler's before.
fn async_parameters<'hir>(
    tcx: TyCtxt<'hir>,
    body: &hir::Body<'hir>,
) -> Result<Vec<Parameter>, CannotCross> {
    let (statements, _) = async_parts(tcx, body)?;
    let mut bound = statements
        .iter()
        .filter_map(|statement| match statement.kind {
            hir::StmtKind::Let(local) => Some(local.pat),
            hir::StmtKind::Item(_) | hir::StmtKind::Expr(_) | hir::StmtKind::Semi(_) => None,
        })
        .filter(|pattern| !pattern.span.is_desugaring(DesugaringKind::Async));
    (0..body.params.len())
        .map(|index| {
            bound
                .next()
                .map(|pattern| of_pattern(index, pattern))
                .ok_or(CannotCross::AdaptedBody)
        })
        .collect()
}

/// Finds an `impl Trait` in a type as it is written, which no annotation in a body writes.
struct Opaque(bool);

impl<'hir> Visitor<'hir> for Opaque {
    fn visit_ty(&mut self, ty: &'hir hir::Ty<'hir, hir::AmbigArg>) {
        if matches!(ty.kind, hir::TyKind::OpaqueDef(..)) {
            self.0 = true;
        }
        walk_ty(self, ty);
    }
}

/// The type an `async fn` says it answers, which the compiler writes as the output of the future
/// it gives, `future`.
fn async_answer<'hir>(future: &'hir hir::Ty<'hir>) -> Option<&'hir hir::Ty<'hir>> {
    let hir::TyKind::OpaqueDef(opaque) = future.kind else {
        return None;
    };
    opaque
        .bounds
        .iter()
        .filter_map(|bound| bound.trait_ref())
        .filter_map(|bound| bound.path.segments.last()?.args)
        .flat_map(|arguments| arguments.constraints)
        .find_map(|constraint| constraint.ty())
}

/// The type `def` says it answers, as its source writes it, or nothing where that holds an `impl
/// Trait`.
pub(super) fn answered(tcx: TyCtxt<'_>, def: LocalDefId) -> Result<Option<String>, CannotCross> {
    let Some(declaration) = tcx.hir_fn_decl_by_hir_id(tcx.local_def_id_to_hir_id(def)) else {
        return Ok(None);
    };
    let hir::FnRetTy::Return(ty) = declaration.output else {
        return Ok(Some("()".to_owned()));
    };
    let ty = if tcx.asyncness(def).is_async() {
        async_answer(ty).ok_or(CannotCross::AdaptedBody)?
    } else {
        ty
    };
    // An `async fn` that says nothing answers nothing.
    if matches!(ty.kind, hir::TyKind::Tup([])) {
        return Ok(Some("()".to_owned()));
    }
    let mut opaque = Opaque(false);
    if let Some(ty) = ty.try_as_ambig_ty() {
        opaque.visit_ty(ty);
    }
    if opaque.0 {
        return Ok(None);
    }
    one_line(tcx, ty.span).map(Some)
}

/// The edits that write `program` into the body of `def`, in place of what the crate has there.
pub(super) fn body_edits(
    resolver: &Resolver<'_>,
    def: LocalDefId,
    program: &str,
) -> Result<Vec<SourceEdit>, CannotCross> {
    let tcx = resolver.tcx;
    if tcx.is_const_fn(def.to_def_id()) {
        return const_body_edits(resolver, def, program);
    }
    let is_async = tcx.asyncness(def).is_async();
    let Bodied {
        file,
        span,
        mut edits,
        taken_apart,
    } = bodied(resolver, def)?;
    let source_file = tcx.sess.source_map().lookup_source_file(span.lo());
    let at = |position: BytePos| {
        let offset = u64::from(source_file.original_relative_byte_pos(position).0);
        Place::Byte(resolver.byte_on_disk(&file, offset))
    };
    let answered = answered(tcx, def)?;
    let opened = if is_async {
        let typed = answered.map_or_else(String::new, |ty| {
            format!(
                "let __rydshift_returned: {CORE}::option::Option<{ty}> = {CORE}::option::Option::None; if let {CORE}::option::Option::Some(returned) = __rydshift_returned {{ return returned; }} "
            )
        });
        format!("{ORIGINAL_ASYNC}(async move {{ {typed}{taken_apart}")
    } else {
        let typed = answered.map_or_else(String::new, |ty| format!(" -> {ty}"));
        format!("{ORIGINAL}(move ||{typed} {{ {taken_apart}")
    };
    // Inside the braces the body starts and ends with.
    let inside = |position: BytePos, step: fn(u32, u32) -> Option<u32>| {
        step(position.0, 1).map(|inside| at(BytePos(inside)))
    };
    let (Some(opening), Some(closing)) = (
        inside(span.lo(), u32::checked_add),
        inside(span.hi(), u32::checked_sub),
    ) else {
        return Err(CannotCross::AdaptedBody);
    };
    edits.push(SourceEdit {
        file: file.clone(),
        place: opening,
        removed: 0,
        text: format!(" if false {{ crate::{MODULE}::{opened}"),
    });
    edits.push(SourceEdit {
        file,
        place: closing,
        removed: 0,
        text: format!(" }}); loop {{}} }} {program} "),
    });
    Ok(edits)
}

/// The body of an adapted function as the source has it, and the edits that name each parameter
/// it takes apart.
pub(super) struct Bodied {
    pub(super) file: std::path::PathBuf,
    /// Where the body is, its braces with it.
    pub(super) span: Span,
    pub(super) edits: Vec<SourceEdit>,
    /// The statements that take those parameters apart again, on one line.
    pub(super) taken_apart: String,
}

/// The body of `def`, and its parameters named.
pub(super) fn bodied(resolver: &Resolver<'_>, def: LocalDefId) -> Result<Bodied, CannotCross> {
    let tcx = resolver.tcx;
    let span = written_body(tcx, def)?;
    let text = source(tcx, span)?;
    if !text.starts_with('{') || !text.ends_with('}') {
        return Err(CannotCross::AdaptedBody);
    }
    let file = file_of(tcx, span).ok_or(CannotCross::AdaptedBody)?;
    let source_file = tcx.sess.source_map().lookup_source_file(span.lo());
    let at = |position: BytePos| {
        let offset = u64::from(source_file.original_relative_byte_pos(position).0);
        Place::Byte(resolver.byte_on_disk(&file, offset))
    };
    let mut edits = Vec::new();
    let mut taken_apart = String::new();
    for parameter in parameters(tcx, def)? {
        let Some(pattern) = parameter.pattern else {
            continue;
        };
        let written = one_line(tcx, pattern)?;
        // The lines the pattern takes stay where they are.
        let lines = source(tcx, pattern)?.matches('\n').count();
        taken_apart.push_str(&format!("let {written} = {}; ", parameter.name));
        edits.push(SourceEdit {
            file: file.clone(),
            place: at(pattern.lo()),
            removed: u64::try_from(written.len()).unwrap_or(u64::MAX),
            text: format!("{}{}", parameter.name, "\n".repeat(lines)),
        });
    }
    Ok(Bodied {
        file,
        span,
        edits,
        taken_apart,
    })
}

/// Where the body of `def` is in the source, its braces with it.
pub(super) fn written_body(tcx: TyCtxt<'_>, def: LocalDefId) -> Result<Span, CannotCross> {
    let body = tcx.hir_body_owned_by(def);
    if tcx.asyncness(def).is_async() {
        async_parts(tcx, body).map(|(_, written)| written)
    } else {
        Ok(body.value.span)
    }
}
