//! Values of an associated type generic over a parameter of its own whose impl's proofs of its
//! bounds read the layouts of that parameter: its size, the identity of a type built of it, and the
//! growth of a vector of it, of a type built of it and one the impl knows, and of one built of it
//! and a parameter of the impl's that the trait's argument names, each handed by the use of the
//! bound, of an impl that writes the type and of one that takes the trait's default, and by a
//! generic caller of the use.

use std::any::TypeId;

trait Measured {
    fn size(&self) -> usize;

    fn grown(&self) -> usize;

    fn same(&self, other: TypeId) -> bool;
}

struct Held<V>(V);

impl<V: Clone + 'static> Measured for Held<V> {
    fn size(&self) -> usize {
        std::mem::size_of::<V>()
    }

    fn grown(&self) -> usize {
        let mut held = Vec::new();
        held.extend([self.0.clone()]);
        held.capacity()
    }

    fn same(&self, other: TypeId) -> bool {
        TypeId::of::<V>() == other
    }
}

trait Holder<Tag> {
    type Holding<V>: Measured
    where
        V: Clone + 'static;

    type Defaulted<V>: Measured
        = Held<V>
    where
        V: Clone + 'static;

    fn hold<V: Clone + 'static>(&self, value: V) -> Self::Holding<V>;

    fn defaulted<V: Clone + 'static>(&self, value: V) -> Self::Defaulted<V>;
}

/// An impl of no parameters, whose type is built of the type's own parameter and a type it knows.
struct Boxes;

impl Holder<u8> for Boxes {
    type Holding<V>
        = Held<(V, u8)>
    where
        V: Clone + 'static;

    fn hold<V: Clone + 'static>(&self, value: V) -> Held<(V, u8)> {
        Held((value, 1))
    }

    fn defaulted<V: Clone + 'static>(&self, value: V) -> Held<V> {
        Held(value)
    }
}

/// An impl whose type is built of the type's own parameter and of the impl's, which the trait's
/// argument names.
struct Tagged<Tag>(Tag);

impl<Tag: Clone + 'static> Holder<Tag> for Tagged<Tag> {
    type Holding<V>
        = Held<(Tag, V)>
    where
        V: Clone + 'static;

    fn hold<V: Clone + 'static>(&self, value: V) -> Held<(Tag, V)> {
        Held((self.0.clone(), value))
    }

    fn defaulted<V: Clone + 'static>(&self, value: V) -> Held<V> {
        Held(value)
    }
}

fn shown<M: Measured>(measured: &M) -> String {
    format!(
        "{} {} {} {} {} {}",
        measured.size(),
        measured.grown(),
        measured.same(TypeId::of::<u16>()),
        measured.same(TypeId::of::<(u16, u8)>()),
        measured.same(TypeId::of::<(u32, u16)>()),
        measured.same(TypeId::of::<u8>())
    )
}

fn held<Tag, H: Holder<Tag>>(holder: &H) -> String {
    format!(
        "{} | {} | {}",
        shown(&holder.hold(7_u16)),
        shown(&holder.defaulted(5_u8)),
        shown(&holder.defaulted([3_u64; 3]))
    )
}

/// What a use of the bound hands is itself handed by its caller.
fn held_at<Tag, H: Holder<Tag>, Value: Clone + 'static>(holder: &H, value: Value) -> String {
    format!(
        "{} | {}",
        shown(&holder.hold(value.clone())),
        shown(&holder.defaulted(value))
    )
}

pub(super) fn laid_bounds() {
    println!("{}", held(&Boxes));
    println!("{}", held(&Tagged(9_u32)));
    println!("{}", held_at(&Boxes, 'x'));
    println!("{}", held_at(&Tagged(2_i8), (4_u16, 5_u8)));
}
