//! Values of an associated type generic over a parameter of its own used in generic code through
//! a bound by a trait of the crate's whose methods take and give types of the crate's generic at
//! a constant, and holding a projection, that name the trait's associated type: a grid of a
//! constant's cells, and a listing that holds the first item of what it lists, normalized and as
//! the projection of the trait's associated type.

use std::fmt::Debug;

/// A type of the crate's generic at a constant.
#[derive(Debug)]
struct Grid<P, const N: usize> {
    cells: [P; N],
    tag: u8,
}

/// A type of the crate's that holds a projection of its parameter.
#[derive(Debug)]
struct Listed<C: IntoIterator> {
    items: C,
    first: Option<C::Item>,
}

trait Shaped: Debug {
    type Part: Debug + Clone;
    type Bag: Debug + Clone + IntoIterator<Item = u16>;

    fn grid(&self) -> Grid<Self::Part, 2>;

    fn sized(&self, grid: Grid<Self::Part, 3>) -> usize;

    fn listed(&self) -> Listed<Vec<Self::Part>>;

    fn bagged(&self) -> Listed<Self::Bag>;

    fn unlisted(&self, listed: Listed<Self::Bag>) -> usize;
}

trait Shaper {
    type Shape<V>: Shaped
    where
        V: Debug + Clone;

    fn shape<V: Debug + Clone>(&self, value: V) -> Self::Shape<V>;
}

#[derive(Debug)]
struct Square<V>(V, u8);

impl<V: Debug + Clone> Shaped for Square<V> {
    type Part = (V, u8);
    type Bag = Vec<u16>;

    fn grid(&self) -> Grid<(V, u8), 2> {
        Grid {
            cells: [(self.0.clone(), 0), (self.0.clone(), self.1)],
            tag: self.1,
        }
    }

    fn sized(&self, grid: Grid<(V, u8), 3>) -> usize {
        grid.cells.len().wrapping_add(usize::from(grid.tag))
    }

    fn listed(&self) -> Listed<Vec<(V, u8)>> {
        let items = vec![(self.0.clone(), 1), (self.0.clone(), 2)];
        Listed {
            first: items.first().cloned(),
            items,
        }
    }

    fn bagged(&self) -> Listed<Vec<u16>> {
        let items = vec![u16::from(self.1), 40];
        Listed {
            first: items.first().copied(),
            items,
        }
    }

    fn unlisted(&self, listed: Listed<Vec<u16>>) -> usize {
        listed
            .items
            .len()
            .wrapping_add(usize::from(listed.first.unwrap_or(0)))
    }
}

struct Shaping(u8);

impl Shaper for Shaping {
    type Shape<V>
        = Square<V>
    where
        V: Debug + Clone;

    fn shape<V: Debug + Clone>(&self, value: V) -> Square<V> {
        Square(value, self.0)
    }
}

fn shapes<S: Shaper>(shaper: &S) -> String {
    let square = shaper.shape('q');
    let grid = square.grid();
    let shown = format!("{grid:?}");
    let first = grid.cells.first().cloned();
    let [left, right] = square.grid().cells;
    let sized = square.sized(Grid {
        cells: [left, right.clone(), right],
        tag: 4,
    });
    let listed = square.listed();
    let bagged = square.bagged();
    let shown_bag = format!("{bagged:?}");
    let unlisted = square.unlisted(bagged);
    format!("{shown} {first:?} {sized} {listed:?} {shown_bag} {unlisted}")
}

pub(super) fn constant_records() {
    println!("{}", shapes(&Shaping(3)));
    println!("{}", shapes(&Shaping(7)));
}
