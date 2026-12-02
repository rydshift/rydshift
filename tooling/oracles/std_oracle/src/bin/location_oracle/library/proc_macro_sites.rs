//! The sites of `proc_macro` outside a procedural macro: the bridge every span and token is made
//! by, which the oracle does not have, the checks of a constructor made before it asks, and where
//! a stream's `FromIterator` and `Extend` call the iterator they are handed.
extern crate proc_macro;

use std::cell::RefCell;
use std::io;
use std::marker::PhantomData;
use std::panic::Location;
use std::rc::Rc;

use proc_macro::{Literal, Punct, Spacing, Span, TokenStream, TokenTree};

use super::super::{record, record_caught, written};

type Log = Rc<RefCell<Vec<(&'static str, &'static Location<'static>)>>>;

/// Yields nothing, noting where its own `size_hint` and `for_each` are called.
struct Noted<T> {
    log: Log,
    items: PhantomData<T>,
}

impl<T> Iterator for Noted<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        None
    }
    #[track_caller]
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.log
            .borrow_mut()
            .push(("size_hint", Location::caller()));
        (0, Some(0))
    }
    #[track_caller]
    fn for_each<F: FnMut(T)>(self, _visit: F) {
        self.log.borrow_mut().push(("for_each", Location::caller()));
    }
}

/// Records where `run` has the iterator it is handed asked its `size_hint`, as `hinted`, and its
/// `for_each` called, as `visited`.
fn record_noted<T>(hinted: &str, visited: &str, run: impl FnOnce(Noted<T>)) -> io::Result<()> {
    let log = Log::default();
    run(Noted {
        log: Rc::clone(&log),
        items: PhantomData,
    });
    for (name, method) in [(hinted, "size_hint"), (visited, "for_each")] {
        let location = log
            .borrow()
            .iter()
            .find(|(noted, _)| *noted == method)
            .map(|(_, location)| written(location));
        record(
            name,
            location.ok_or_else(|| io::Error::other(format!("`{name}` was never called"))),
        )?;
    }
    Ok(())
}

fn record_iterated() -> io::Result<()> {
    record_noted(
        "procMacroFromTreesSizeHint",
        "procMacroFromTreesForEach",
        |trees: Noted<TokenTree>| {
            let _stream: TokenStream = trees.collect();
        },
    )?;
    record_noted(
        "procMacroFromStreamsSizeHint",
        "procMacroFromStreamsForEach",
        |streams: Noted<TokenStream>| {
            let _stream: TokenStream = streams.collect();
        },
    )?;
    record_noted(
        "procMacroExtendTreesSizeHint",
        "procMacroExtendTreesForEach",
        |trees: Noted<TokenTree>| TokenStream::new().extend(trees),
    )?;
    record_noted(
        "procMacroExtendStreamsSizeHint",
        "procMacroExtendStreamsForEach",
        |streams: Noted<TokenStream>| TokenStream::new().extend(streams),
    )
}

pub(super) fn record_sites() -> io::Result<()> {
    record_iterated()?;
    record_caught("procMacroBridge", || {
        let _span = Span::call_site();
    })?;
    record_caught("procMacroPunctNew", || {
        let _punct = Punct::new(std::hint::black_box('a'), Spacing::Alone);
    })?;
    record_caught("procMacroLiteralF32Unsuffixed", || {
        let _literal = Literal::f32_unsuffixed(std::hint::black_box(f32::NAN));
    })?;
    record_caught("procMacroLiteralF32Suffixed", || {
        let _literal = Literal::f32_suffixed(std::hint::black_box(f32::NAN));
    })?;
    record_caught("procMacroLiteralF64Unsuffixed", || {
        let _literal = Literal::f64_unsuffixed(std::hint::black_box(f64::NAN));
    })?;
    record_caught("procMacroLiteralF64Suffixed", || {
        let _literal = Literal::f64_suffixed(std::hint::black_box(f64::NAN));
    })?;
    Ok(())
}
