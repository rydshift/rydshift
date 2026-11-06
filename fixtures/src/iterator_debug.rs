//! `Debug` of each standard iterator the runtimes model, including its changing state.

#[derive(Debug)]
pub struct Holder<I: std::fmt::Debug> {
    pub items: I,
}

fn show<I: std::fmt::Debug>(name: &str, value: &I) {
    println!("{name}: {value:?}");
    println!("{name} pretty: {value:#?}");
}

#[expect(
    clippy::map_identity,
    reason = "a `Map` of a `Chars` is what is written, whatever its closure does"
)]
pub fn main() {
    let values = [1, 2, 3];
    let mut iter = values.iter();
    show("slice", &iter);
    iter.next();
    show("slice stepped", &iter);

    let mut mutable_values = [4, 5];
    let mut mutable = mutable_values.iter_mut();
    show("slice mut", &mutable);
    mutable.next();
    show("slice mut stepped", &mutable);

    let mut owned = vec!["one", "two"].into_iter();
    owned.next();
    println!("{:?}", Holder { items: owned });
    let mut pretty_owned = vec!["one", "two"].into_iter();
    pretty_owned.next();
    println!(
        "{:#?}",
        Holder {
            items: pretty_owned
        }
    );

    let mut mapped = [1, 2, 3].iter().map(|value| value * 2);
    show("map", &mapped);
    mapped.next();
    show("map stepped", &mapped);
    show("map chars", &"ab".chars().map(|character| character));

    let mut filtered = [1, 2, 3].iter().filter(|value| **value > 1);
    show("filter", &filtered);
    filtered.next();
    show("filter stepped", &filtered);

    let mut filtered_map = [1, 2, 3]
        .iter()
        .filter_map(|value| (*value % 2 == 0).then_some(*value));
    show("filter_map", &filtered_map);
    filtered_map.next();
    show("filter_map stepped", &filtered_map);

    let mut chars = "aé".chars();
    show("chars", &chars);
    chars.next();
    show("chars stepped", &chars);

    let mut bytes = "aé".bytes();
    show("bytes", &bytes);
    bytes.next();
    show("bytes stepped", &bytes);

    let mut indices = "aé".char_indices();
    show("indices", &indices);
    indices.next();
    show("indices stepped", &indices);

    let mut enumerated = "ab".chars().enumerate();
    show("enumerate", &enumerated);
    enumerated.next();
    show("enumerate stepped", &enumerated);
    show(
        "enumerate map",
        &[1, 2].iter().map(|value| value * 2).enumerate(),
    );

    show("array", &[1, 2].into_iter());
    show("option", &Some(4).into_iter());
    show("option iter", &Some(4).iter());
    show("once", &std::iter::once(5));
    show("empty", &std::iter::empty::<i32>());

    let mut taken = [1, 2, 3].iter().take(2);
    show("take", &taken);
    taken.next();
    show("take stepped", &taken);

    let mut skipped = [1, 2, 3].iter().skip(2);
    show("skip", &skipped);
    skipped.next();
    show("skip stepped", &skipped);

    let mut take_while = [1, 2, 3].iter().take_while(|value| **value < 2);
    show("take_while", &take_while);
    take_while.next();
    take_while.next();
    show("take_while stopped", &take_while);

    let mut skip_while = [1, 2, 3].iter().skip_while(|value| **value < 2);
    show("skip_while", &skip_while);
    skip_while.next();
    show("skip_while stepped", &skip_while);

    let mut reversed = [1, 2, 3].iter().rev();
    show("rev", &reversed);
    reversed.next();
    show("rev stepped", &reversed);

    let mut step_by = [1, 2, 3, 4].iter().step_by(2);
    show("step_by", &step_by);
    step_by.next();
    show("step_by stepped", &step_by);

    show("repeat", &std::iter::repeat(8));
    let mut repeat_n = std::iter::repeat_n(9, 2);
    show("repeat_n", &repeat_n);
    repeat_n.next();
    show("repeat_n stepped", &repeat_n);

    show("inspect", &[1, 2].iter().inspect(|_| {}));

    let mut zipped = [1, 2].iter().zip([3, 4].iter());
    show("zip", &zipped);
    zipped.next();
    show("zip stepped", &zipped);
    let mut zipped_chars = "ab".chars().zip([3, 4].iter());
    show("zip of chars", &zipped_chars);
    zipped_chars.next();
    show("zip of chars stepped", &zipped_chars);
    show(
        "zip of maps",
        &[1, 2].iter().map(|value| value + 1).zip(0..2),
    );

    let mut chained = [1].iter().chain([2].iter());
    show("chain", &chained);
    chained.next();
    show("chain first ended", &chained);
    chained.next();
    chained.next();
    show("chain ended", &chained);

    let mut peekable = [1].iter().peekable();
    show("peekable", &peekable);
    peekable.peek();
    show("peekable peeked", &peekable);
    peekable.next();
    peekable.next();
    show("peekable ended", &peekable);

    let mut fused = [1].iter().fuse();
    show("fuse", &fused);
    fused.next();
    fused.next();
    show("fuse ended", &fused);

    let mut copied = [1, 2].iter().copied();
    show("copied", &copied);
    copied.next();
    show("copied stepped", &copied);

    let strings = [String::from("one"), String::from("two")];
    let mut cloned = strings.iter().cloned();
    show("cloned", &cloned);
    cloned.next();
    show("cloned stepped", &cloned);
}
