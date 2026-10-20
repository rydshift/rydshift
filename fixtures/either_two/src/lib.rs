//! A later major version of `either`, which a dependent uses beside the version from crates.io:
//! two crates of one name, with items of the same names, each translated into a directory of its
//! own and imported from it.

pub mod sides;

pub enum Either<L, R> {
    Left(L),
    Right(R),
}

impl<L, R> Either<L, R> {
    /// Which side holds the value, by the name of the side.
    pub fn side(&self) -> &'static str {
        match self {
            Either::Left(_) => sides::LEFT,
            Either::Right(_) => sides::RIGHT,
        }
    }
}
