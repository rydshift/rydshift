//! Values of an associated type generic over a parameter of its own used in generic code through
//! bounds by the iterator traits that leave its items open: stepped from either end, measured,
//! counted, folded, searched, reversed and mapped, and collected, by the impl's own methods where
//! it writes them, and by Rust's where it does not, of an impl of the crate's types and of one of
//! the standard library's, each item handed back to the trait, which knows its type.

trait Lines {
    type Of<V>: DoubleEndedIterator + ExactSizeIterator
    where
        V: Copy + std::fmt::Debug;

    fn lines<V: Copy + std::fmt::Debug>(&self, values: Vec<V>) -> Self::Of<V>;

    fn shown<V: Copy + std::fmt::Debug>(&self, item: &<Self::Of<V> as Iterator>::Item) -> String;
}

/// An item of the crate's, which is not the value it is made of.
#[derive(Debug)]
struct Line<V> {
    value: V,
    number: usize,
}

/// An iterator of the crate's, which writes its own `nth`, `count` and `last`.
struct Numbered<V> {
    values: Vec<V>,
    front: usize,
    back: usize,
}

impl<V: Copy> Numbered<V> {
    fn line(&self, at: usize) -> Option<Line<V>> {
        Some(Line {
            value: *self.values.get(at)?,
            number: at.wrapping_add(1),
        })
    }
}

impl<V: Copy> Iterator for Numbered<V> {
    type Item = Line<V>;

    fn next(&mut self) -> Option<Line<V>> {
        if self.front >= self.back {
            return None;
        }
        let line = self.line(self.front);
        self.front = self.front.wrapping_add(1);
        line
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let left = self.back.saturating_sub(self.front);
        (left, Some(left))
    }

    fn nth(&mut self, index: usize) -> Option<Line<V>> {
        println!("own nth {index}");
        self.front = self.front.saturating_add(index).min(self.back);
        self.next()
    }

    fn count(self) -> usize {
        println!("own count");
        self.back.saturating_sub(self.front)
    }

    fn last(mut self) -> Option<Line<V>> {
        println!("own last");
        self.next_back()
    }
}

impl<V: Copy> DoubleEndedIterator for Numbered<V> {
    fn next_back(&mut self) -> Option<Line<V>> {
        if self.front >= self.back {
            return None;
        }
        self.back = self.back.wrapping_sub(1);
        self.line(self.back)
    }
}

impl<V: Copy> ExactSizeIterator for Numbered<V> {}

/// An impl of the crate's types.
struct Owned;

impl Lines for Owned {
    type Of<V>
        = Numbered<V>
    where
        V: Copy + std::fmt::Debug;

    fn lines<V: Copy + std::fmt::Debug>(&self, values: Vec<V>) -> Numbered<V> {
        Numbered {
            back: values.len(),
            values,
            front: 0,
        }
    }

    fn shown<V: Copy + std::fmt::Debug>(&self, item: &Line<V>) -> String {
        format!("{}:{:?}", item.number, item.value)
    }
}

/// An impl of the standard library's types.
struct Library;

impl Lines for Library {
    type Of<V>
        = std::iter::Enumerate<std::vec::IntoIter<V>>
    where
        V: Copy + std::fmt::Debug;

    fn lines<V: Copy + std::fmt::Debug>(
        &self,
        values: Vec<V>,
    ) -> std::iter::Enumerate<std::vec::IntoIter<V>> {
        values.into_iter().enumerate()
    }

    fn shown<V: Copy + std::fmt::Debug>(&self, item: &(usize, V)) -> String {
        format!("{}={:?}", item.0, item.1)
    }
}

fn walked<S: Lines>(source: &S) -> String {
    let mut lines = source.lines(vec![3_u8, 1, 4, 1, 5, 9, 2]);
    let first = lines.next().map(|item| source.shown::<u8>(&item));
    let back = lines.next_back().map(|item| source.shown::<u8>(&item));
    let length = lines.len();
    let skipped = lines.nth(1).map(|item| source.shown::<u8>(&item));
    let rest: Vec<String> = lines.rev().map(|item| source.shown::<u8>(&item)).collect();
    let counted = source.lines(vec!['a', 'b', 'c']).count();
    let last = source
        .lines(vec![1_i32, 2, 3])
        .last()
        .map(|item| source.shown::<i32>(&item));
    let collected: Vec<_> = source.lines(vec![7_u16, 8]).collect();
    let gathered: Vec<String> = collected
        .iter()
        .map(|item| source.shown::<u16>(item))
        .collect();
    let folded = source
        .lines(vec![2_u8, 3, 4])
        .fold(String::new(), |text, item| {
            text + &source.shown::<u8>(&item)
        });
    let found = source
        .lines(vec![5_u8, 6, 7])
        .rposition(|item| source.shown::<u8>(&item).contains('6'));
    let largest = source
        .lines(vec![2_u8, 9, 4])
        .max_by_key(|item| source.shown::<u8>(item));
    let largest = largest.map(|item| source.shown::<u8>(&item));
    format!(
        "{first:?} {back:?} {length} {skipped:?} {rest:?} {counted} {last:?} {gathered:?} {folded} {found:?} {largest:?}"
    )
}

pub(super) fn open_items() {
    println!("{}", walked(&Owned));
    println!("{}", walked(&Library));
}
