//! Values of an associated type generic over a parameter of its own used in generic code through
//! a bound by a trait of the crate's: methods whose where-clauses fix what a bound they take gives
//! by the trait's associated type, by traits of the standard library's and by one of the crate's,
//! methods that take and give the trait's associated type inside a struct and an enum of the
//! crate's, and values of the associated type the bound leaves open, formatted, compared and
//! dropped in generic code.

use std::fmt::Debug;

trait Labeller<P> {
    fn label(&self, part: &P) -> String;
}

struct Brackets;

impl<P: Debug> Labeller<P> for Brackets {
    fn label(&self, part: &P) -> String {
        format!("[{part:?}]")
    }
}

#[derive(Debug)]
struct Wrapped<P> {
    part: P,
    count: u8,
}

#[derive(Debug)]
enum Either<P> {
    Left(P),
    Right(u8),
    Neither,
}

/// A type of the crate's that holds itself.
#[derive(Debug)]
enum Chain<P> {
    Link(P, Box<Chain<P>>),
    End,
}

trait Piece: Debug {
    type Part: Debug + PartialEq + Clone;

    fn part(&self) -> Self::Part;

    fn matches<U: PartialEq<Self::Part>>(&self, other: U) -> bool;

    fn copied(&self) -> Self::Part
    where
        Self::Part: Clone;

    fn labelled<L: Labeller<Self::Part>>(&self, labeller: &L) -> String;

    fn wrapped(&self, count: u8) -> Wrapped<Self::Part>;

    fn chosen(&self, either: Either<Self::Part>) -> String;

    fn chained(&self, links: u8) -> Chain<Self::Part>;

    fn length(&self, chain: Chain<Self::Part>) -> usize;
}

trait Maker {
    type Made<V>: Piece
    where
        V: Debug + Clone + PartialEq;

    fn make<V: Debug + Clone + PartialEq>(&self, value: V) -> Self::Made<V>;
}

#[derive(Debug)]
struct Tile<V>(V, u8);

impl<V: Debug + Clone + PartialEq> Piece for Tile<V> {
    type Part = (V, u8);

    fn part(&self) -> (V, u8) {
        (self.0.clone(), self.1)
    }

    fn matches<U: PartialEq<(V, u8)>>(&self, other: U) -> bool {
        other == self.part()
    }

    fn copied(&self) -> (V, u8)
    where
        (V, u8): Clone,
    {
        let part = self.part();
        (part.0.clone(), part.1.wrapping_add(10))
    }

    fn labelled<L: Labeller<(V, u8)>>(&self, labeller: &L) -> String {
        labeller.label(&self.part())
    }

    fn wrapped(&self, count: u8) -> Wrapped<(V, u8)> {
        Wrapped {
            part: self.part(),
            count,
        }
    }

    fn chosen(&self, either: Either<(V, u8)>) -> String {
        match either {
            Either::Left(part) => format!("left {part:?} of {:?}", self.0),
            Either::Right(count) => format!("right {count}"),
            Either::Neither => "neither".to_owned(),
        }
    }

    fn chained(&self, links: u8) -> Chain<(V, u8)> {
        (0..links).fold(Chain::End, |chain, link| {
            Chain::Link((self.0.clone(), link), Box::new(chain))
        })
    }

    fn length(&self, chain: Chain<(V, u8)>) -> usize {
        match chain {
            Chain::Link(_, rest) => self.length(*rest).wrapping_add(1),
            Chain::End => 0,
        }
    }
}

struct Workshop(u8);

impl Maker for Workshop {
    type Made<V>
        = Tile<V>
    where
        V: Debug + Clone + PartialEq;

    fn make<V: Debug + Clone + PartialEq>(&self, value: V) -> Tile<V> {
        Tile(value, self.0)
    }
}

fn pieces<M: Maker>(maker: &M) -> String {
    let piece = maker.make(7_u16);
    let part = piece.part();
    let shown = format!("{part:?}");
    let same = piece.matches(piece.part());
    let equal = part == piece.copied();
    let copied = piece.copied();
    let labelled = piece.labelled(&Brackets);
    let wrapped = piece.wrapped(3);
    let unwrapped = (wrapped.part == part, wrapped.count);
    let chosen = [
        piece.chosen(Either::Left(piece.part())),
        piece.chosen(Either::Right(4)),
        piece.chosen(Either::Neither),
    ];
    let chain = piece.chained(3);
    let shown_chain = format!("{chain:?}");
    let length = piece.length(chain);
    format!(
        "{shown} {same} {equal} {copied:?} {labelled} {wrapped:?} {unwrapped:?} {chosen:?} {piece:?} {shown_chain} {length}"
    )
}

pub(super) fn crate_bounds() {
    println!("{}", pieces(&Workshop(2)));
    println!("{}", pieces(&Workshop(5)));
}
