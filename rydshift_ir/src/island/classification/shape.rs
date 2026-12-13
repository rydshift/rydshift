//! The parts of a value that crosses holding what does not cross as bytes: the containers of the
//! standard library around them, each written and read part by part.

/// What a part of a value crosses as, one kind of which is bytes through its codec.
pub trait Part: PartialEq {
    const ENCODED: Self;
}

/// A value as its parts, each crossing as a `Part` says. A value all of whose parts are bytes is
/// one part: its whole codec writes and reads it.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Shape<Crossed> {
    Part(Crossed),
    Option(Box<Shape<Crossed>>),
    Result(Box<Shape<Crossed>>, Box<Shape<Crossed>>),
    /// A `ControlFlow`: what it breaks with, then what it continues with.
    ControlFlow(Box<Shape<Crossed>>, Box<Shape<Crossed>>),
    Tuple(Vec<Shape<Crossed>>),
    /// A vector: its elements, then its capacity as its codec writes it.
    Vec(Box<Shape<Crossed>>),
    Box(Box<Shape<Crossed>>),
    /// A boxed slice, or the elements of a slice lent to be changed: how many, then each.
    Slice(Box<Shape<Crossed>>),
    Array(Box<Shape<Crossed>>),
    /// An ordered map, by what its values are: its keys are bytes.
    BTreeMap(Box<Shape<Crossed>>),
    /// A hash map of the default hasher, by what its values are: its keys are bytes.
    HashMap(Box<Shape<Crossed>>),
    Range(Box<Shape<Crossed>>),
}

impl<Crossed: Part> Shape<Crossed> {
    pub const ENCODED: Self = Shape::Part(Crossed::ENCODED);

    /// Whether the value is bytes and nothing else.
    pub fn is_encoded(&self) -> bool {
        *self == Self::ENCODED
    }

    /// `holder` of `held`, which is bytes where what it holds is.
    pub fn holding(held: Self, holder: impl FnOnce(Box<Self>) -> Self) -> Self {
        if held.is_encoded() {
            held
        } else {
            holder(Box::new(held))
        }
    }

    /// `holder` of one of two values, which is bytes where both are.
    pub fn either(
        first: Self,
        second: Self,
        holder: impl FnOnce(Box<Self>, Box<Self>) -> Self,
    ) -> Self {
        if first.is_encoded() && second.is_encoded() {
            first
        } else {
            holder(Box::new(first), Box::new(second))
        }
    }

    /// A tuple of `fields`, which is bytes where each of them is.
    pub fn tuple(fields: Vec<Self>) -> Self {
        if fields.iter().all(Shape::is_encoded) {
            Self::ENCODED
        } else {
            Shape::Tuple(fields)
        }
    }
}

impl<Crossed> Shape<Crossed> {
    /// The same containers around what `part` makes of each part.
    pub fn map<Other>(&self, part: &impl Fn(&Crossed) -> Other) -> Shape<Other> {
        let held = |inner: &Shape<Crossed>| Box::new(inner.map(part));
        match self {
            Shape::Part(crossed) => Shape::Part(part(crossed)),
            Shape::Option(inner) => Shape::Option(held(inner)),
            Shape::Result(success, failure) => Shape::Result(held(success), held(failure)),
            Shape::ControlFlow(broken, continued) => {
                Shape::ControlFlow(held(broken), held(continued))
            }
            Shape::Tuple(fields) => {
                Shape::Tuple(fields.iter().map(|field| field.map(part)).collect())
            }
            Shape::Vec(inner) => Shape::Vec(held(inner)),
            Shape::Box(inner) => Shape::Box(held(inner)),
            Shape::Slice(inner) => Shape::Slice(held(inner)),
            Shape::Array(inner) => Shape::Array(held(inner)),
            Shape::BTreeMap(inner) => Shape::BTreeMap(held(inner)),
            Shape::HashMap(inner) => Shape::HashMap(held(inner)),
            Shape::Range(inner) => Shape::Range(held(inner)),
        }
    }

    /// Whether any part is one `found` says.
    pub fn any(&self, found: &impl Fn(&Crossed) -> bool) -> bool {
        match self {
            Shape::Part(crossed) => found(crossed),
            Shape::Result(first, second) | Shape::ControlFlow(first, second) => {
                first.any(found) || second.any(found)
            }
            Shape::Tuple(fields) => fields.iter().any(|field| field.any(found)),
            Shape::Option(inner)
            | Shape::Vec(inner)
            | Shape::Box(inner)
            | Shape::Slice(inner)
            | Shape::Array(inner)
            | Shape::BTreeMap(inner)
            | Shape::HashMap(inner)
            | Shape::Range(inner) => inner.any(found),
        }
    }
}
