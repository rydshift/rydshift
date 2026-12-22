//! The adapter of a `const fn`, which const code may call as well as the program: the function
//! selects, as the standard library's own do, between the body it has in the crate, which const
//! code runs and which rustc evaluates, and the call of the island function, which the program
//! does. Each is a function of its own beside it, written on the lines the body is on.

use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{GenericParamDefKind, TyCtxt};
use rustc_span::{BytePos, Span};
use rydshift_ir::island::adapters::{Place, SourceEdit};
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::shim::values::{CONST_ARM, RUNTIME_ARM, SELECTING_FEATURES};

use super::Helper;
use super::convert::CORE;
use super::edits::{Bodied, answered, bodied, parameters, source};
use crate::resolve::Resolver;

/// What the module of island values is analysed with for a `const fn` that crosses by an
/// adapter: nothing but the features it selects with.
pub(super) fn selecting() -> (String, Helper) {
    (
        "selecting".to_owned(),
        Helper {
            program: String::new(),
            island: String::new(),
            features: SELECTING_FEATURES.map(str::to_owned).into(),
            home: None,
        },
    )
}

/// Whether the `const fn` `def` selects between its body and the island's call itself. Beside a
/// method of a trait's impl no function can be written, and the two bodies of one that gives an
/// `impl Trait` would give two types: the body of either stays as the crate has it, which const
/// code runs, and the program calls a function in its place (`runtime.rs`).
pub(super) fn selects_itself(tcx: TyCtxt<'_>, def: LocalDefId) -> Result<bool, CannotCross> {
    Ok(matches!(
        tcx.def_kind(tcx.local_parent(def)),
        DefKind::Mod | DefKind::Impl { of_trait: false }
    ) && answered(tcx, def)?.is_some())
}

/// The edits that have the `const fn` `def` select between its body and `program`.
pub(super) fn const_body_edits(
    resolver: &Resolver<'_>,
    def: LocalDefId,
    program: &str,
) -> Result<Vec<SourceEdit>, CannotCross> {
    let tcx = resolver.tcx;
    let parent = tcx.local_parent(def);
    let Bodied {
        file,
        span,
        mut edits,
        taken_apart: _,
    } = bodied(resolver, def)?;
    let node = tcx.hir_node_by_def_id(def);
    let signature = node.fn_sig().ok_or(CannotCross::AdaptedBody)?;
    let name = node.ident().ok_or(CannotCross::AdaptedBody)?;
    let header = Header {
        start: signature.span.lo(),
        text: source(tcx, signature.span.with_hi(span.lo()))?,
    };
    let constant = header.written(&[(name.span, format!("{CONST_ARM}{name}"))])?;
    let named = parameters(tcx, def)?;
    let mut replaced = vec![(name.span, format!("{RUNTIME_ARM}{name}"))];
    replaced.extend(
        named
            .iter()
            .filter_map(|parameter| Some((parameter.pattern?, parameter.name.clone()))),
    );
    let runtime = header.written(&replaced)?;
    let runtime = runtime
        .strip_prefix("const")
        .filter(|rest| rest.starts_with(char::is_whitespace))
        .ok_or(CannotCross::AdaptedBody)?;
    let path = if matches!(tcx.def_kind(parent), DefKind::Mod) {
        ""
    } else {
        "Self::"
    };
    let turbofish = turbofish(tcx, def);
    let arguments: String = named
        .iter()
        .map(|parameter| format!("{}, ", parameter.name))
        .collect();
    let source_file = tcx.sess.source_map().lookup_source_file(span.lo());
    let at = |position: BytePos| {
        let offset = u64::from(source_file.original_relative_byte_pos(position).0);
        Place::Byte(resolver.byte_on_disk(&file, offset))
    };
    let (Some(opening), Some(closing)) = (
        span.lo().0.checked_add(1).map(|inside| at(BytePos(inside))),
        span.hi().0.checked_sub(1).map(|inside| at(BytePos(inside))),
    ) else {
        return Err(CannotCross::AdaptedBody);
    };
    edits.push(SourceEdit {
        file: file.clone(),
        place: opening,
        removed: 0,
        text: format!(
            " {CORE}::intrinsics::const_eval_select(({arguments}), {path}{CONST_ARM}{name}{turbofish}, {path}{RUNTIME_ARM}{name}{turbofish}) }} {constant} {{"
        ),
    });
    edits.push(SourceEdit {
        file,
        place: closing,
        removed: 0,
        text: format!(" }} {runtime} {{ {program} "),
    });
    Ok(edits)
}

/// The signature of a function as its source writes it, from its first qualifier to its body.
struct Header {
    start: BytePos,
    text: String,
}

impl Header {
    /// The header on one line, with what is at each span of `replaced` written over.
    fn written(&self, replaced: &[(Span, String)]) -> Result<String, CannotCross> {
        let mut replaced: Vec<&(Span, String)> = replaced.iter().collect();
        replaced.sort_by_key(|(span, _)| std::cmp::Reverse(span.lo()));
        let mut text = self.text.clone();
        for (span, written) in replaced {
            let offset = |position: BytePos| {
                position
                    .0
                    .checked_sub(self.start.0)
                    .and_then(|offset| usize::try_from(offset).ok())
            };
            let (Some(from), Some(to)) = (offset(span.lo()), offset(span.hi())) else {
                return Err(CannotCross::AdaptedBody);
            };
            if span.from_expansion() || !text.is_char_boundary(from) || to > text.len() {
                return Err(CannotCross::AdaptedBody);
            }
            text.replace_range(from..to, written);
        }
        // A comment ends with its line.
        if text.contains('\n') && text.contains("//") {
            return Err(CannotCross::AdaptedBody);
        }
        Ok(text.replace('\n', " ").trim_end().to_owned())
    }
}

/// The arguments `def`'s own type and const parameters are named by, where it has any: each of
/// the two functions takes them as it does.
fn turbofish(tcx: TyCtxt<'_>, def: LocalDefId) -> String {
    let named: Vec<String> = tcx
        .generics_of(def)
        .own_params
        .iter()
        .filter(|parameter| match parameter.kind {
            GenericParamDefKind::Type { synthetic, .. } => !synthetic,
            GenericParamDefKind::Const { .. } => true,
            GenericParamDefKind::Lifetime => false,
        })
        .map(|parameter| parameter.name.to_string())
        .collect();
    if named.is_empty() {
        String::new()
    } else {
        format!("::<{}>", named.join(", "))
    }
}
