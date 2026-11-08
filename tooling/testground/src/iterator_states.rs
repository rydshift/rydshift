//! Covers: fixtures::iterator_debug.
//! `Debug` and `{:#?}` of each standard iterator the runtimes model, fresh and after a step, so
//! the state each holds shows: slices, owned vectors in a derived holder, maps, filters, text,
//! enumerations, options, sources, adapters that take, skip, reverse, step, repeat, zip, chain,
//! peek, fuse, copy and clone.

#[derive(Debug)]
pub struct Holder<I: std::fmt::Debug> {
    pub items: I,
}

fn show<I: std::fmt::Debug>(name: &str, value: &I) {
    println!("{name}: {value:?}");
    println!("{name} pretty: {value:#?}");
}

/// Shows `iterator`, steps it `steps` times, and shows it again.
fn stepped<I: Iterator + std::fmt::Debug>(name: &str, mut iterator: I, steps: usize) {
    show(name, &iterator);
    for _ in 0..steps {
        iterator.next();
    }
    show(name, &iterator);
}

#[expect(
    clippy::map_identity,
    reason = "a `Map` of a `Chars` is what is written, whatever its closure does"
)]
pub fn main() {
    let values = [1, 2, 3];
    stepped("slice", values.iter(), 1);
    let mut mutable_values = [4, 5];
    stepped("slice mut", mutable_values.iter_mut(), 1);
    let mut owned = vec!["one", "two"].into_iter();
    owned.next();
    let holder = Holder { items: owned };
    println!("{holder:?}");
    println!("{holder:#?}");
    stepped("map", [1, 2, 3].iter().map(|value| value * 2), 1);
    show("map chars", &"ab".chars().map(|character| character));
    stepped("filter", [1, 2, 3].iter().filter(|value| **value > 1), 1);
    stepped(
        "filter_map",
        [1, 2, 3]
            .iter()
            .filter_map(|value| (*value % 2 == 0).then_some(*value)),
        1,
    );
    stepped("chars", "aé".chars(), 1);
    stepped("bytes", "aé".bytes(), 1);
    stepped("indices", "aé".char_indices(), 1);
    stepped("enumerate", "ab".chars().enumerate(), 1);
    show(
        "enumerate map",
        &[1, 2].iter().map(|value| value * 2).enumerate(),
    );
    show("array", &[1, 2].into_iter());
    show("option", &Some(4).into_iter());
    show("option iter", &Some(4).iter());
    show("once", &std::iter::once(5));
    show("empty", &std::iter::empty::<i32>());
    stepped("take", [1, 2, 3].iter().take(2), 1);
    stepped("skip", [1, 2, 3].iter().skip(2), 1);
    stepped(
        "take_while",
        [1, 2, 3].iter().take_while(|value| **value < 2),
        2,
    );
    stepped(
        "skip_while",
        [1, 2, 3].iter().skip_while(|value| **value < 2),
        1,
    );
    stepped("rev", [1, 2, 3].iter().rev(), 1);
    stepped("step_by", [1, 2, 3, 4].iter().step_by(2), 1);
    show("repeat", &std::iter::repeat(8));
    stepped("repeat_n", std::iter::repeat_n(9, 2), 1);
    show("inspect", &[1, 2].iter().inspect(|_| {}));
    stepped("zip", [1, 2].iter().zip([3, 4].iter()), 1);
    stepped("zip of chars", "ab".chars().zip([3, 4].iter()), 1);
    show(
        "zip of maps",
        &[1, 2].iter().map(|value| value + 1).zip(0..2),
    );
    stepped("chain first ended", [1].iter().chain([2].iter()), 1);
    stepped("chain ended", [1].iter().chain([2].iter()), 3);
    let mut peekable = [1].iter().peekable();
    peekable.peek();
    show("peekable peeked", &peekable);
    stepped("peekable ended", peekable, 2);
    stepped("fuse ended", [1].iter().fuse(), 2);
    stepped("copied", [1, 2].iter().copied(), 1);
    let strings = [String::from("one"), String::from("two")];
    stepped("cloned", strings.iter().cloned(), 1);
}
