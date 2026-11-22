//! Values of an associated type generic over a parameter of its own used in generic code through
//! bounds of the standard library's beyond cloning and formatting: compared, ordered, added,
//! hashed and made by default, and through a bound by a trait of the crate's with supertraits of
//! its own and of the standard library's and an associated type bound in turn, handed in a function
//! too, its parameter bound by a conversion from the trait's parameter, and a place of one handed
//! to the impl's method and an option of one given back.

use std::cmp::Ordering;
use std::fmt::Debug;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::ops::Add;

trait Measured<Unit: Copy> {
    type Span<V>: PartialEq
        + Ord
        + Hash
        + Default
        + Debug
        + Clone
        + Add<Output = Self::Span<V>>
        + Described
    where
        V: From<Unit> + Ord + Hash + Default + Debug + Clone;

    fn span<V>(&self, value: V) -> Self::Span<V>
    where
        V: From<Unit> + Ord + Hash + Default + Debug + Clone;

    fn widen<V>(&self, span: &mut Self::Span<V>)
    where
        V: From<Unit> + Ord + Hash + Default + Debug + Clone;

    fn maybe<V>(&self, value: V) -> Option<Self::Span<V>>
    where
        V: From<Unit> + Ord + Hash + Default + Debug + Clone;
}

#[derive(PartialEq, Eq, PartialOrd, Ord, Hash, Default, Debug, Clone)]
struct Pair<V>(V, u8);

impl<V> Add for Pair<V> {
    type Output = Pair<V>;

    fn add(self, other: Pair<V>) -> Pair<V> {
        Pair(self.0, self.1.wrapping_add(other.1))
    }
}

trait Named {
    fn name(&self) -> String;
}

trait Described: Named + Debug {
    type Part: Debug;

    fn describe(&self) -> String;

    fn bumped(self, by: u8) -> Self;

    fn part(&self) -> Self::Part;

    fn compared(&self, other: &Self, by: fn(&Self, &Self) -> bool) -> bool;
}

impl<V: Debug> Named for Pair<V> {
    fn name(&self) -> String {
        format!("pair of {:?}", self.0)
    }
}

impl<V: Debug> Described for Pair<V> {
    type Part = u8;

    fn describe(&self) -> String {
        format!("{:?}+{} {:?}", self.0, self.1, self.part())
    }

    fn bumped(self, by: u8) -> Self {
        Pair(self.0, self.1.wrapping_add(by))
    }

    fn part(&self) -> u8 {
        self.1
    }

    fn compared(&self, other: &Self, by: fn(&Self, &Self) -> bool) -> bool {
        by(self, other)
    }
}

struct Ruler(u8);

impl Measured<u8> for Ruler {
    type Span<V>
        = Pair<V>
    where
        V: From<u8> + Ord + Hash + Default + Debug + Clone;

    fn span<V>(&self, value: V) -> Pair<V>
    where
        V: From<u8> + Ord + Hash + Default + Debug + Clone,
    {
        Pair(value.max(V::from(self.0)), self.0)
    }

    fn widen<V>(&self, span: &mut Pair<V>)
    where
        V: From<u8> + Ord + Hash + Default + Debug + Clone,
    {
        span.1 += self.0;
        span.0 = V::from(span.1);
    }

    fn maybe<V>(&self, value: V) -> Option<Pair<V>>
    where
        V: From<u8> + Ord + Hash + Default + Debug + Clone,
    {
        (self.0 > 1).then(|| Pair(value, self.0))
    }
}

fn measured<M: Measured<u8>>(ruler: &M) -> String {
    let small = ruler.span(1_u16);
    let mut large = ruler.span(300_u16);
    ruler.widen(&mut large);
    let sum = small.clone() + large.clone();
    let mut hasher = DefaultHasher::new();
    sum.hash(&mut hasher);
    let ordering: Ordering = small.cmp(&large);
    let described = format!(
        "{} {} {}",
        small.clone().bumped(3).describe(),
        large.name(),
        small.compared(&large, |one, other| one < other)
    );
    format!(
        "{sum:?} {} {} {ordering:?} {:?} {:?} {:?} {} {described}",
        small == large,
        small < large,
        M::Span::<u16>::default(),
        std::cmp::max(small, large),
        ruler.maybe(5_u16),
        hasher.finish()
    )
}

pub(super) fn standard_bounds() {
    println!("{}", measured(&Ruler(4)));
    println!("{}", measured(&Ruler(1)));
    let ruler = Ruler(2);
    let mut direct = ruler.span(7_u32);
    ruler.widen(&mut direct);
    println!("{direct:?} {:?}", ruler.maybe(9_u64));
}
