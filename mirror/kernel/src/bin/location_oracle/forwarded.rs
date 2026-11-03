//! Where an adapter that hands `count` or `last` on to the iterator it wraps calls it: the
//! location `Repeat`'s, which track their caller, panic at. Each repeat is opaque to the compiler,
//! which would otherwise refuse an iteration it sees never ends.
use std::hint::black_box;
use std::io;
use std::iter::{once, repeat};

use super::record_caught;

/// The oracle field of a forwarded site, in the iterators family.
pub(super) fn field(name: &str) -> Option<&'static str> {
    same_named_fields!("iterators", name;
        "fuseCountSource", "fuseLastSource", "enumerateCountSource", "skipCountSource",
        "skipLastSource", "chainCountFirst", "chainCountSecond", "chainLastFirst",
        "chainLastSecond", "flattenCountInner", "flattenLastInner", "peekableCountSource",
        "peekableCountPeeked", "peekableLastSource", "copiedCountSource", "copiedLastSource",
        "boxLastSource",
    )
}

pub(super) fn record() -> io::Result<()> {
    record_caught("fuseCountSource", || {
        let _count = black_box(repeat(())).fuse().count();
    })?;
    record_caught("fuseLastSource", || {
        let _last = black_box(repeat(())).fuse().last();
    })?;
    record_caught("enumerateCountSource", || {
        let _count = black_box(repeat(())).enumerate().count();
    })?;
    record_caught("skipCountSource", || {
        let _count = black_box(repeat(())).skip(1).count();
    })?;
    record_caught("skipLastSource", || {
        let _last = black_box(repeat(())).skip(1).last();
    })?;
    record_caught("chainCountFirst", || {
        let _count = black_box(repeat(())).chain(once(())).count();
    })?;
    record_caught("chainCountSecond", || {
        let _count = once(()).chain(black_box(repeat(()))).count();
    })?;
    record_caught("chainLastFirst", || {
        let _last = black_box(repeat(())).chain(once(())).last();
    })?;
    record_caught("chainLastSecond", || {
        let _last = once(()).chain(black_box(repeat(()))).last();
    })?;
    record_caught("flattenCountInner", || {
        let _count = [black_box(repeat(()))].into_iter().flatten().count();
    })?;
    record_caught("flattenLastInner", || {
        let _last = [black_box(repeat(()))].into_iter().flatten().last();
    })?;
    record_caught("peekableCountSource", || {
        let _count = black_box(repeat(())).peekable().count();
    })?;
    record_caught("peekableCountPeeked", || {
        let mut peekable = black_box(repeat(())).peekable();
        let _peeked = peekable.peek();
        let _count = peekable.count();
    })?;
    record_caught("peekableLastSource", || {
        let _last = black_box(repeat(())).peekable().last();
    })?;
    record_caught("copiedCountSource", || {
        let _count = black_box(repeat(&())).copied().count();
    })?;
    record_caught("copiedLastSource", || {
        let _last = black_box(repeat(&())).copied().last();
    })?;
    record_caught("boxLastSource", || {
        let _last = Box::new(black_box(repeat(()))).last();
    })?;
    Ok(())
}
