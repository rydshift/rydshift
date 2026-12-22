//! `ToOwned::clone_into`, written as the calls the standard library's impl for what it is called
//! on makes: text is written over the string lent, a slice over the vector, operating-system text
//! and a path over theirs, and a value `Clone` makes is cloned into the place.

use rustc_attr_ir::LangItem;
use rustc_middle::ty::{GenericArgsRef, Ty, TyKind, TypeVisitableExt};
use rustc_span::Symbol;
use rydshift_ir::body::{Block, Statement};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_sites::{LibrarySite, SlicesSite};
use rydshift_ir::symbol::{CallerLocation, LocalId, StdPanicSite};

use super::super::body::BodyResolver;
use super::site::{CallOperands, CallSite};
use crate::resolve::selection::std_trait_def;

mod parts;
mod vectors;

/// What `clone_into` is called on, which says what the impl it reaches does.
#[derive(Clone, Copy)]
pub(super) enum ClonedInto<'tcx> {
    /// `str`: the string is cleared and the text pushed onto it.
    Text,
    /// `[T]` of a `Copy` element: the vector is cleared and the slice's elements copied onto it.
    CopiedSlice,
    /// `[T]`: the vector is cut to the slice's length, what is left cloned from the slice's
    /// first elements, and the rest cloned onto it.
    ClonedSlice(Ty<'tcx>),
    /// `OsStr`: the text is cleared and pushed onto.
    OsText,
    /// `Path`: the path's text is cleared and pushed onto.
    Path,
    /// A value `Clone` makes, which the place is cloned from.
    Value(Ty<'tcx>),
    /// A type whose impl is its own, or `CStr`, whose `clone_into` writes what `to_owned` makes
    /// over the place.
    Owned(Ty<'tcx>),
}

/// A local the calls are written over, and its type.
#[derive(Clone, Copy)]
struct Bound<'tcx> {
    local: LocalId,
    ty: Ty<'tcx>,
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// What `clone_into` at `generic_args` is called on, where it is one whose impl the call is
    /// written as.
    pub(super) fn cloned_into(
        &self,
        generic_args: GenericArgsRef<'tcx>,
    ) -> Option<ClonedInto<'tcx>> {
        let tcx = self.resolver.tcx;
        let borrowed = generic_args.types().next()?;
        let named = |name: &str| tcx.get_diagnostic_item(Symbol::intern(name));
        Some(match borrowed.kind() {
            TyKind::Str => ClonedInto::Text,
            TyKind::Slice(element)
                if tcx.type_is_copy_modulo_regions(self.typing_env, *element) =>
            {
                ClonedInto::CopiedSlice
            }
            TyKind::Slice(element) => ClonedInto::ClonedSlice(*element),
            TyKind::Adt(adt, _) if named("OsStr") == Some(adt.did()) => ClonedInto::OsText,
            TyKind::Adt(adt, _) if named("Path") == Some(adt.did()) => ClonedInto::Path,
            _ if borrowed.has_param() => return None,
            // A type `Clone` makes has `T: Clone`'s impl alone, which no impl of its own overlaps.
            _ if borrowed.is_sized(tcx, self.typing_env)
                && self.implements(StdTrait::Clone, borrowed) =>
            {
                ClonedInto::Value(borrowed)
            }
            _ => ClonedInto::Owned(borrowed),
        })
    }

    /// The call of `clone_into` on `cloned` at `site`, handed `operands`: the source, then the
    /// place it is cloned into.
    pub(super) fn clone_into_call(
        &mut self,
        cloned: ClonedInto<'tcx>,
        site: &CallSite<'tcx>,
        operands: CallOperands<'_>,
    ) -> ExpressionKind {
        let span = site.span;
        let (Some(source_ty), Some(target_ty)) = (
            site.operands.first().copied(),
            site.operands.get(1).copied(),
        ) else {
            return self
                .unsupported_call(site, "`ToOwned::clone_into` without its operands")
                .kind;
        };
        let TyKind::Ref(_, owned, _) = target_ty.kind() else {
            return self
                .unsupported_call(site, "`ToOwned::clone_into` of no place to clone into")
                .kind;
        };
        let owned = *owned;
        let mut resolved = self.resolved_operands(operands).into_iter();
        let (Some(source), Some(target)) = (resolved.next(), resolved.next()) else {
            return self
                .unsupported_call(site, "`ToOwned::clone_into` without its operands")
                .kind;
        };
        let mut statements = Vec::new();
        let source = self.let_bound(&mut statements, "source", source, span);
        let target = self.let_bound(&mut statements, "target", target, span);
        self.cloned_into_place(
            cloned,
            site,
            statements,
            Bound {
                local: source,
                ty: source_ty,
            },
            (
                Bound {
                    local: target,
                    ty: target_ty,
                },
                owned,
            ),
        )
    }

    /// The calls `clone_into` makes on `cloned`, the local `source` cloned into what `target`
    /// refers to, an `owned`, after `statements`.
    fn cloned_into_place(
        &mut self,
        cloned: ClonedInto<'tcx>,
        site: &CallSite<'tcx>,
        mut statements: Vec<Statement>,
        Bound {
            local: source,
            ty: source_ty,
        }: Bound<'tcx>,
        (
            Bound {
                local: target,
                ty: target_ty,
            },
            owned,
        ): (Bound<'tcx>, Ty<'tcx>),
    ) -> ExpressionKind {
        let tcx = self.resolver.tcx;
        let span = site.span;
        let unit = tcx.types.unit;
        let shared = |ty: Ty<'tcx>| Ty::new_imm_ref(tcx, tcx.lifetimes.re_erased, ty);
        let mut calls: Vec<Expression> = Vec::new();
        match cloned {
            ClonedInto::Owned(borrowed) => {
                let to_owned = std_trait_def(tcx, StdTrait::ToOwned)
                    .and_then(|to_owned| self.trait_member(to_owned, "to_owned"));
                let made = self.library_part(
                    to_owned,
                    tcx.mk_args(&[borrowed.into()]),
                    vec![(self.local_read(source, source_ty, span), source_ty)],
                    owned,
                    site,
                );
                let at = self.resolver.span(span);
                calls.push(Expression {
                    span: at,
                    ty: self.ty(unit, span),
                    kind: ExpressionKind::Assign {
                        target: Box::new(Expression {
                            span: at,
                            ty: self.ty(owned, span),
                            kind: ExpressionKind::Deref(Box::new(
                                self.local_read(target, target_ty, span),
                            )),
                        }),
                        value: Box::new(made),
                    },
                });
            }
            ClonedInto::Value(value) => {
                let clone_from = std_trait_def(tcx, StdTrait::Clone)
                    .and_then(|clone| self.trait_member(clone, "clone_from"));
                let mut cloned_from = self.library_part(
                    clone_from,
                    tcx.mk_args(&[value.into()]),
                    vec![
                        (self.mut_reborrow(target, target_ty, span), target_ty),
                        (self.local_read(source, source_ty, span), source_ty),
                    ],
                    unit,
                    site,
                );
                // The library calls `clone_from`, which reports its line where it tracks.
                if let ExpressionKind::Call { call, .. } = &mut cloned_from.kind {
                    let line = CallerLocation::Std(StdPanicSite::Library(
                        LibrarySite::ToOwnedCloneIntoValue,
                    ));
                    call.caller = call.caller.map(|_| line);
                    call.site = Some(line);
                }
                calls.push(cloned_from);
            }
            ClonedInto::Text => {
                let string = tcx.lang_items().get(LangItem::String);
                let clear = string.and_then(|string| self.inherent_method(string, "clear"));
                let push_str = string.and_then(|string| self.inherent_method(string, "push_str"));
                calls.push(self.library_part(
                    clear,
                    tcx.mk_args(&[]),
                    vec![(self.mut_reborrow(target, target_ty, span), target_ty)],
                    unit,
                    site,
                ));
                calls.push(self.library_part(
                    push_str,
                    tcx.mk_args(&[]),
                    vec![
                        (self.mut_reborrow(target, target_ty, span), target_ty),
                        (self.local_read(source, source_ty, span), source_ty),
                    ],
                    unit,
                    site,
                ));
            }
            ClonedInto::CopiedSlice | ClonedInto::ClonedSlice(_) => {
                let TyKind::Adt(_, vec_args) = owned.kind() else {
                    return self
                        .unsupported_call(site, "`ToOwned::clone_into` of a slice into no vector")
                        .kind;
                };
                let vec = tcx.get_diagnostic_item(Symbol::intern("Vec"));
                let vec_method = |resolver: &Self, name: &str| {
                    vec.and_then(|vec| resolver.inherent_method(vec, name))
                };
                let extend = vec_method(self, "extend_from_slice");
                if let ClonedInto::ClonedSlice(element) = cloned {
                    let slice_args = tcx.mk_args(&[element.into()]);
                    let usize_ty = tcx.types.usize;
                    // `target.truncate(self.len())`
                    let length = self.library_part(
                        self.slice_method("len"),
                        slice_args,
                        vec![(self.local_read(source, source_ty, span), source_ty)],
                        usize_ty,
                        site,
                    );
                    calls.push(self.library_part(
                        vec_method(self, "truncate"),
                        vec_args,
                        vec![
                            (self.mut_reborrow(target, target_ty, span), target_ty),
                            (length, usize_ty),
                        ],
                        unit,
                        site,
                    ));
                    // `let (init, tail) = self.split_at(target.len())`
                    let read_vec = shared(owned);
                    let target_length = self.library_part(
                        vec_method(self, "len"),
                        vec_args,
                        vec![(
                            self.shared_reborrow(target, target_ty, read_vec, span),
                            read_vec,
                        )],
                        usize_ty,
                        site,
                    );
                    let parts_ty = Ty::new_tup(tcx, &[source_ty, source_ty]);
                    let split = self.library_part(
                        self.slice_method("split_at"),
                        slice_args,
                        vec![
                            (self.local_read(source, source_ty, span), source_ty),
                            (target_length, usize_ty),
                        ],
                        parts_ty,
                        site,
                    );
                    statements.extend(calls.drain(..).map(Statement::Expression));
                    let parts = self.let_bound(&mut statements, "parts", split, span);
                    let part = |resolver: &mut Self, index: usize| Expression {
                        span: resolver.resolver.span(span),
                        ty: resolver.ty(source_ty, span),
                        kind: ExpressionKind::TupleField {
                            base: Box::new(resolver.local_read(parts, parts_ty, span)),
                            index,
                        },
                    };
                    // `target.clone_from_slice(init)`
                    let slice_mut =
                        Ty::new_mut_ref(tcx, tcx.lifetimes.re_erased, Ty::new_slice(tcx, element));
                    let as_mut_slice = self.library_part(
                        vec_method(self, "as_mut_slice"),
                        vec_args,
                        vec![(self.mut_reborrow(target, target_ty, span), target_ty)],
                        slice_mut,
                        site,
                    );
                    let init = part(self, 0);
                    let mut cloned_from = self.library_part(
                        self.slice_method("clone_from_slice"),
                        slice_args,
                        vec![(as_mut_slice, slice_mut), (init, source_ty)],
                        unit,
                        site,
                    );
                    // The library's call, which tracks its caller, hands each element's
                    // `clone_from` its own line.
                    if let ExpressionKind::Call { call, .. } = &mut cloned_from.kind {
                        let line = CallerLocation::Std(StdPanicSite::Slices(
                            SlicesSite::SliceCloneIntoElement,
                        ));
                        call.caller = Some(line);
                        call.site = Some(line);
                    }
                    calls.push(cloned_from);
                    // `target.extend_from_slice(tail)`
                    let tail = part(self, 1);
                    calls.push(self.library_part(
                        extend,
                        vec_args,
                        vec![
                            (self.mut_reborrow(target, target_ty, span), target_ty),
                            (tail, source_ty),
                        ],
                        unit,
                        site,
                    ));
                } else {
                    calls.push(self.library_part(
                        vec_method(self, "clear"),
                        vec_args,
                        vec![(self.mut_reborrow(target, target_ty, span), target_ty)],
                        unit,
                        site,
                    ));
                    calls.push(self.library_part(
                        extend,
                        vec_args,
                        vec![
                            (self.mut_reborrow(target, target_ty, span), target_ty),
                            (self.local_read(source, source_ty, span), source_ty),
                        ],
                        unit,
                        site,
                    ));
                }
            }
            ClonedInto::OsText | ClonedInto::Path => {
                let os_string = tcx.get_diagnostic_item(Symbol::intern("OsString"));
                let os_string_ty = os_string.map(|os_string| {
                    tcx.type_of(os_string)
                        .instantiate_identity()
                        .skip_normalization()
                });
                let os_str = tcx.get_diagnostic_item(Symbol::intern("OsStr"));
                let (Some(os_string), Some(os_string_ty), Some(os_str)) =
                    (os_string, os_string_ty, os_str)
                else {
                    return self
                        .unsupported_call(site, "`ToOwned::clone_into` of operating-system text")
                        .kind;
                };
                let os_str_ty = tcx
                    .type_of(os_str)
                    .instantiate_identity()
                    .skip_normalization();
                let text_mut = Ty::new_mut_ref(tcx, tcx.lifetimes.re_erased, os_string_ty);
                let text_ref = shared(os_str_ty);
                // The text a path holds is changed where the path is, and what the path refers to read as text.
                let (cleared, text_source) = if matches!(cloned, ClonedInto::Path) {
                    let path_buf = tcx.get_diagnostic_item(Symbol::intern("PathBuf"));
                    let path = tcx.get_diagnostic_item(Symbol::intern("Path"));
                    let as_mut_os_string = path_buf
                        .and_then(|path_buf| self.inherent_method(path_buf, "as_mut_os_string"));
                    let as_os_str = path.and_then(|path| self.inherent_method(path, "as_os_str"));
                    let cleared = self.library_part(
                        as_mut_os_string,
                        tcx.mk_args(&[]),
                        vec![(self.mut_reborrow(target, target_ty, span), target_ty)],
                        text_mut,
                        site,
                    );
                    let text_source = self.library_part(
                        as_os_str,
                        tcx.mk_args(&[]),
                        vec![(self.local_read(source, source_ty, span), source_ty)],
                        text_ref,
                        site,
                    );
                    let text = self.let_bound(&mut statements, "text", cleared, span);
                    (text, text_source)
                } else {
                    (target, self.local_read(source, source_ty, span))
                };
                calls.push(self.library_part(
                    self.inherent_method(os_string, "clear"),
                    tcx.mk_args(&[]),
                    vec![(self.mut_reborrow(cleared, text_mut, span), text_mut)],
                    unit,
                    site,
                ));
                calls.push(self.library_part(
                    self.inherent_method(os_string, "push"),
                    tcx.mk_args(&[text_ref.into()]),
                    vec![
                        (self.mut_reborrow(cleared, text_mut, span), text_mut),
                        (text_source, text_ref),
                    ],
                    unit,
                    site,
                ));
            }
        }
        statements.extend(calls.into_iter().map(Statement::Expression));
        ExpressionKind::Block(Block {
            statements,
            tail: None,
        })
    }
}
