//! Values of an associated type generic over a parameter of its own whose impl's proofs of its
//! bounds read the layout of a projection of a parameter of the impl's, which no trait argument
//! names, at that own parameter: looked up in the program's table by the identities of both,
//! which the impl's record and the use of the bound each hand, of the use and of a generic caller
//! of it.

use std::marker::PhantomData;

trait Shaped {
    type Out<Item>;
}

struct Same;

impl Shaped for Same {
    type Out<Item> = Item;
}

struct Paired;

impl Shaped for Paired {
    type Out<Item> = (Item, Item);
}

trait Measured {
    fn size(&self) -> usize;

    fn grown(&self) -> usize;
}

struct Held<V>(PhantomData<V>);

impl<V> Measured for Held<V> {
    fn size(&self) -> usize {
        std::mem::size_of::<V>()
    }

    #[expect(
        clippy::reserve_after_initialization,
        reason = "an empty vector grows by the layout of what it holds"
    )]
    fn grown(&self) -> usize {
        let mut held: Vec<V> = Vec::new();
        held.reserve(1);
        held.capacity()
    }
}

trait Holder {
    type Holding<V>: Measured;

    fn hold<V>(&self) -> Self::Holding<V>;
}

/// An impl whose type is built of a projection of its parameter, which no trait argument names,
/// at the type's own parameter.
struct Shaping<Shape>(PhantomData<Shape>);

impl<Shape: Shaped> Holder for Shaping<Shape> {
    type Holding<V> = Held<<Shape as Shaped>::Out<V>>;

    fn hold<V>(&self) -> Held<<Shape as Shaped>::Out<V>> {
        Held(PhantomData)
    }
}

fn measured<H: Holder>(holder: &H) -> String {
    let small = holder.hold::<u16>();
    let large = holder.hold::<[u8; 3]>();
    format!(
        "{} {} {} {}",
        small.size(),
        small.grown(),
        large.size(),
        large.grown()
    )
}

/// What the use of the bound hands is itself handed by its caller.
fn measured_at<H: Holder, Value>(holder: &H) -> String {
    let held = holder.hold::<Value>();
    format!("{} {}", held.size(), held.grown())
}

pub(super) fn shaped_bounds() {
    println!("{}", measured(&Shaping::<Same>(PhantomData)));
    println!("{}", measured(&Shaping::<Paired>(PhantomData)));
    println!("{}", measured_at::<_, u64>(&Shaping::<Paired>(PhantomData)));
}
