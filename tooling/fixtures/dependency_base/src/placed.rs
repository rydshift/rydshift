//! A value TypeScript and Swift both hold by value, whose places this crate's reachable functions
//! read from the references a caller hands them and give back: a published translation of the
//! crate takes and gives those references as the places they were made of.

use std::marker::ConstParamTy;
use std::ptr;

/// A name alone, which TypeScript holds as its variant's name and Swift as a value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

/// Whether `first` and `second` are one place.
pub fn same_side(first: &Side, second: &Side) -> bool {
    ptr::eq(first, second)
}

/// Where `side` lies.
pub fn side_address(side: &Side) -> usize {
    ptr::from_ref(side).addr()
}

/// `first` where `left`, else `second`: the reference handed, which keeps its place.
pub fn pick<'side>(first: &'side Side, second: &'side Side, left: bool) -> &'side Side {
    if left { first } else { second }
}

/// The side of a grid, and the length of its rows, each computed from a constant.
pub const SIZE: usize = 2 * 3;
pub const LEN: usize = SIZE - 2;

/// A corner of a grid of `CELLS` cells a side: a name alone, which both back ends hold by value,
/// whose type carries a constant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Corner<const CELLS: usize> {
    Near,
    Far,
}

/// Whether `first` and `second` are one place, of a type that carries a computed constant.
pub fn same_corner(first: &Corner<{ SIZE + 1 }>, second: &Corner<{ SIZE + 1 }>) -> bool {
    ptr::eq(first, second)
}

/// `first` where `near`, else `second`: the reference handed, which keeps its place.
pub fn corner_of<'corner>(
    first: &'corner Corner<{ SIZE + 1 }>,
    second: &'corner Corner<{ SIZE + 1 }>,
    near: bool,
) -> &'corner Corner<{ SIZE + 1 }> {
    if near { first } else { second }
}

/// Whether `first` and `second`, rows of a length computed from a constant, are one place.
pub fn same_row(first: &[u8; LEN], second: &[u8; LEN]) -> bool {
    ptr::eq(first, second)
}

/// The size of a board: a value of the crate's that a const parameter takes.
#[derive(ConstParamTy, Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dims {
    pub wide: usize,
    pub high: usize,
}

/// A board of two by three.
pub const SMALL: Dims = Dims { wide: 2, high: 3 };

/// A tile of a board of `DIMS`: a name alone, which both back ends hold by value, whose type
/// carries a constant built of parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tile<const DIMS: Dims> {
    Plain,
    Marked,
}

/// A tile of the small board, which a crate names without writing its constant.
pub type SmallTile = Tile<SMALL>;

/// Whether `first` and `second` are one place, of a type that carries a constant built of parts.
pub fn same_tile(first: &Tile<SMALL>, second: &Tile<SMALL>) -> bool {
    ptr::eq(first, second)
}

/// `first` where `plain`, else `second`: the reference handed, which keeps its place.
pub fn tile_of<'tile>(
    first: &'tile Tile<SMALL>,
    second: &'tile Tile<SMALL>,
    plain: bool,
) -> &'tile Tile<SMALL> {
    if plain { first } else { second }
}

/// Whether `first` and `second`, rows one longer than `CELLS`, are one place: their length is
/// computed of the const parameter.
pub fn same_padded<const CELLS: usize>(first: &[u8; CELLS + 1], second: &[u8; CELLS + 1]) -> bool
where
    [(); CELLS + 1]:,
{
    ptr::eq(first, second)
}

/// `same_padded` at three cells, for a crate without `generic_const_exprs`, which cannot prove
/// the computed length well-formed at a call of its own.
pub fn same_padded_three(first: &[u8; 4], second: &[u8; 4]) -> bool {
    same_padded::<3>(first, second)
}
