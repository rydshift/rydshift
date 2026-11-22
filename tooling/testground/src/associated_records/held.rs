//! A value of an associated type generic over a parameter of its own, held by a type whose impl
//! is bound by an iterator of closures generic code takes as functions: the type crosses to that
//! generic code as the impl holds its `Self`, the value dropped there by the glue the impl of its
//! trait gives and written by the witness of its bound.

use std::fmt::Debug;

trait Shaped {
    type Shape<U>: Debug
    where
        U: Debug;
}

struct Boxy;

impl Shaped for Boxy {
    type Shape<U>
        = (String, Vec<U>)
    where
        U: Debug;
}

trait Advance {
    fn advance(&mut self) -> Option<String>;
}

struct Packed<I, S: Shaped>(I, S, S::Shape<u8>);

impl<I: Iterator<Item = F>, F: Fn() -> i32, S: Shaped> Advance for Packed<I, S> {
    fn advance(&mut self) -> Option<String> {
        self.0
            .next()
            .map(|function| format!("{} {:?}", function(), self.2))
    }
}

fn offset(base: i32, by: i32) -> impl Fn() -> i32 + Clone + 'static {
    move || base + by
}

fn advanced<T: Advance>(value: &mut T) -> Option<String> {
    value.advance()
}

fn dropped<T: Advance>(mut value: T) -> Option<String> {
    value.advance()
}

pub(super) fn held_projections() {
    let mut packed = Packed(
        vec![offset(10, 1), offset(10, 2)].into_iter(),
        Boxy,
        (String::from("held"), vec![3, 4]),
    );
    println!("{:?}", advanced(&mut packed));
    println!("{:?} {:?}", advanced(&mut packed), packed.advance());
    let moved = Packed(
        vec![offset(20, 3)].into_iter(),
        Boxy,
        (String::from("moved"), vec![5]),
    );
    println!("{:?}", dropped(moved));
}
