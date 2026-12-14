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
    /// A deque: its elements, then its buffer's capacity and where in it they begin.
    VecDeque(Box<Shape<Crossed>>),
    LinkedList(Box<Shape<Crossed>>),
    /// A heap: its elements in the order of the vector it is in, then that one's capacity.
    BinaryHeap(Box<Shape<Crossed>>),
    /// An ordered map: the shape of its tree, then its keys and values.
    BTreeMap(Box<Shape<Crossed>>, Box<Shape<Crossed>>),
    /// An ordered set: the shape of its tree, then its elements.
    BTreeSet(Box<Shape<Crossed>>),
    /// A hash map: its hasher, its table, then its keys and values.
    HashMap(Box<HashedShape<Crossed>>),
    /// A hash set: its elements, then its hasher, which crosses before them.
    HashSet(Box<Shape<Crossed>>, Box<Shape<Crossed>>),
    Range(Box<Shape<Crossed>>),
}

/// The parts of a hash map.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct HashedShape<Crossed> {
    pub state: Shape<Crossed>,
    pub key: Shape<Crossed>,
    pub value: Shape<Crossed>,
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

    /// A hash map of a hasher, keys and values, which is bytes where each of them is.
    pub fn hash_map(state: Self, key: Self, value: Self) -> Self {
        if state.is_encoded() && key.is_encoded() && value.is_encoded() {
            state
        } else {
            Shape::HashMap(Box::new(HashedShape { state, key, value }))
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
            Shape::VecDeque(inner) => Shape::VecDeque(held(inner)),
            Shape::LinkedList(inner) => Shape::LinkedList(held(inner)),
            Shape::BinaryHeap(inner) => Shape::BinaryHeap(held(inner)),
            Shape::BTreeMap(key, value) => Shape::BTreeMap(held(key), held(value)),
            Shape::BTreeSet(inner) => Shape::BTreeSet(held(inner)),
            Shape::HashMap(hashed) => Shape::HashMap(Box::new(HashedShape {
                state: hashed.state.map(part),
                key: hashed.key.map(part),
                value: hashed.value.map(part),
            })),
            Shape::HashSet(inner, state) => Shape::HashSet(held(inner), held(state)),
            Shape::Range(inner) => Shape::Range(held(inner)),
        }
    }

    /// Whether any part is one `found` says.
    pub fn any(&self, found: &impl Fn(&Crossed) -> bool) -> bool {
        match self {
            Shape::Part(crossed) => found(crossed),
            Shape::Result(first, second)
            | Shape::ControlFlow(first, second)
            | Shape::BTreeMap(first, second)
            | Shape::HashSet(first, second) => first.any(found) || second.any(found),
            Shape::HashMap(hashed) => {
                hashed.state.any(found) || hashed.key.any(found) || hashed.value.any(found)
            }
            Shape::Tuple(fields) => fields.iter().any(|field| field.any(found)),
            Shape::Option(inner)
            | Shape::Vec(inner)
            | Shape::Box(inner)
            | Shape::Slice(inner)
            | Shape::Array(inner)
            | Shape::VecDeque(inner)
            | Shape::LinkedList(inner)
            | Shape::BinaryHeap(inner)
            | Shape::BTreeSet(inner)
            | Shape::Range(inner) => inner.any(found),
        }
    }
}
