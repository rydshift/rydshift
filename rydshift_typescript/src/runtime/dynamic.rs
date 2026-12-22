//! Members of a trait object, of its vtable, and of the runtime's `Dyn` namespace.

use rydshift_ir::std_item::StdType;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DynField {
    Data,
    Layout,
    Vtable,
}

impl DynField {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Data => "data",
            Self::Layout => "layout",
            Self::Vtable => "vtable",
        }
    }
}

/// How the value a trait object owns is dropped, and how the object crosses a message.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DynDrop {
    /// The runtime's symbol a vtable keys the owned value's drop glue by.
    Glue,
    /// The runtime's symbol a vtable keys the key of its object's copy by.
    CopyKey,
    /// The runtime's symbol a vtable is marked by where its object's value is one a `&mut`
    /// reaches through a `Ref`.
    Placed,
    /// The runtime function that runs that glue.
    Run,
}

impl DynDrop {
    pub const fn as_str(self) -> &'static str {
        match self {
            // A symbol, so no member named by a trait can be it.
            Self::Glue => "DROP_GLUE",
            Self::CopyKey => "COPY_KEY",
            Self::Placed => "PLACED",
            Self::Run => "drop",
        }
    }
}

/// Members of the runtime's `Destructor`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DestructorMember {
    /// The symbol a value keeps the records of its destructor's bounds under.
    Records,
    /// The symbol a value keeps the layouts its destructor reads under.
    Layouts,
}

impl DestructorMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Records => "RECORDS",
            Self::Layouts => "LAYOUTS",
        }
    }
}

/// Members of the runtime's `Closure`, which keeps what a closure owns.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClosureMethod {
    Owning,
    /// An async closure that owns what it captured, which the future of a call that consumes it
    /// takes over.
    OwningAsync,
    /// A function that calls a closure with integers converted between the runtime's holding and
    /// the crate's, which drops and clones as the closure does.
    Crossed,
    Drop,
    /// A closure that holds values a clone copies, with how it is made again.
    Remade,
    /// A vector moved into generic code that takes its elements as functions, each made one.
    CallablesOf,
    /// A closure that tracks its caller, handed where the library calls it from several lines.
    Tracking,
    /// A callable of a type parameter, handed where the library calls it from one line.
    Located,
    /// A closure that tracks its caller, marked as one where it is made.
    Tracked,
    /// The line of a borrow's impl of the function traits, by the trait a call goes through.
    Forwarded,
    /// The function made of a value of the program's, which carries the value, and the value it
    /// carries, which what generic code gives back is again.
    Callable,
    /// The function generic code takes for a `&mut` of one, which carries the borrow.
    Borrowed,
    HeldBy,
    /// What `FnOnce` takes of the function made of a value of the program's: the value.
    Taken,
    /// The glue of a value of the program's, for the functions made of one.
    HeldGlue,
    /// Turns each element of a vector, an array or a slice in place.
    MapInPlace,
    MapSliceInPlace,
    MapShared,
    MapWeak,
    MapFirst,
    MapOnce,
    MapLazy,
    MapRangeEnds,
    MapInner,
    MapChainFirst,
    MapChainSecond,
    MapWriter,
    MapLineWriter,
    MapReader,
    MapIntoInnerWriter,
    HeldRecord,
    ItemsOf,
    /// Turns what an iterator of a slice has left, in place.
    MapRemaining,
    /// The function of a function that takes each argument as any code hands it.
    Adapted,
    VariantOf,
    MapDeque,
    MapList,
    MapHeap,
    MapHashSet,
    MapTreeSet,
    MapHashKeys,
    MapHashValues,
    MapTreeKeys,
    MapTreeValues,
    MapHashEntry,
    MapBorrowed,
    MapGuarded,
    MapTreeEntry,
    MapHeld,
}

impl ClosureMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Owning => "owning",
            Self::OwningAsync => "owningAsync",
            Self::Crossed => "crossed",
            Self::Drop => "drop",
            Self::Remade => "remade",
            Self::CallablesOf => "callablesOf",
            Self::Tracking => "tracking",
            Self::Located => "located",
            Self::Tracked => "tracked",
            Self::Forwarded => "forwarded",
            Self::Callable => "callable",
            Self::Borrowed => "borrowed",
            Self::HeldBy => "heldBy",
            Self::Taken => "taken",
            Self::HeldGlue => "heldGlue",
            Self::MapInPlace => "mapInPlace",
            Self::MapSliceInPlace => "mapSliceInPlace",
            Self::MapShared => "mapShared",
            Self::MapWeak => "mapWeak",
            Self::MapFirst => "mapFirst",
            Self::MapOnce => "mapOnce",
            Self::MapLazy => "mapLazy",
            Self::MapRangeEnds => "mapRangeEnds",
            Self::MapInner => "mapInner",
            Self::MapChainFirst => "mapChainFirst",
            Self::MapChainSecond => "mapChainSecond",
            Self::MapWriter => "mapWriter",
            Self::MapLineWriter => "mapLineWriter",
            Self::MapReader => "mapReader",
            Self::MapIntoInnerWriter => "mapIntoInnerWriter",
            Self::HeldRecord => "heldRecord",
            Self::ItemsOf => "itemsOf",
            Self::MapRemaining => "mapRemaining",
            Self::Adapted => "adapted",
            Self::VariantOf => "variantOf",
            Self::MapDeque => "mapDeque",
            Self::MapList => "mapList",
            Self::MapHeap => "mapHeap",
            Self::MapHashSet => "mapHashSet",
            Self::MapTreeSet => "mapTreeSet",
            Self::MapHashKeys => "mapHashKeys",
            Self::MapHashValues => "mapHashValues",
            Self::MapTreeKeys => "mapTreeKeys",
            Self::MapTreeValues => "mapTreeValues",
            Self::MapHashEntry => "mapHashEntry",
            Self::MapBorrowed => "mapBorrowed",
            Self::MapGuarded => "mapGuarded",
            Self::MapTreeEntry => "mapTreeEntry",
            Self::MapHeld => "mapHeld",
        }
    }
}

/// What tells a `dyn Any` apart: the identity its record holds, and the runtime's test of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum AnyMember {
    TypeId,
    /// `type_id` of a value, which a trait object's record gives as the identity of the value it
    /// was made of; every other record's identity is its type's.
    TypeIdOf,
    Holds,
    DowncastMut,
    /// The test of a `dyn Error`, which reads the identity its object keeps with its layout.
    HoldsError,
    DowncastErrorMut,
}

impl AnyMember {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TypeId => "typeId",
            Self::TypeIdOf => "typeIdOf",
            Self::Holds => "holds",
            Self::DowncastMut => "downcastMut",
            Self::HoldsError => "holdsError",
            Self::DowncastErrorMut => "downcastErrorMut",
        }
    }
}

/// The runtime function that builds the formatting record of a trait object behind wrappers.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DynRecord {
    /// The concrete layout of a sized trait object.
    Layout,
    /// The layout of a value of a type generic code is handed the layout of, the object's own
    /// where the type is a trait object's.
    LayoutOfValue,
    /// The record of a comparison, dereference or indexing trait of a trait object of it.
    ObjectPartialEq,
    ObjectPartialOrd,
    ObjectDeref,
    ObjectDerefMut,
    ObjectIndex,
    ObjectIndexMut,
    /// The record of a hasher, or of what makes one, of a trait object of it.
    ObjectHasher,
    ObjectBuildHasher,
    /// What `Error::description` gives where an impl does not write its own.
    DeprecatedDescription,
}

impl DynRecord {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::DeprecatedDescription => "DEPRECATED_DESCRIPTION",
            Self::ObjectPartialEq => "objectPartialEq",
            Self::ObjectPartialOrd => "objectPartialOrd",
            Self::ObjectDeref => "objectDeref",
            Self::ObjectDerefMut => "objectDerefMut",
            Self::ObjectIndex => "objectIndex",
            Self::ObjectIndexMut => "objectIndexMut",
            Self::ObjectHasher => "objectHasher",
            Self::ObjectBuildHasher => "objectBuildHasher",
            Self::Layout => "layout",
            Self::LayoutOfValue => "layoutOfValue",
        }
    }
}

/// What the runtime's `Unsized` makes of a wrapper, or of a struct, that holds the value an object
/// is made of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnsizedMethod {
    Rc,
    Weak,
    Cell,
    RefCell,
    Ref,
    RefMut,
    Mutex,
    RwLock,
    Struct,
    /// The struct a destructor is handed of one that may hold an object, and the glue of that.
    Source,
    Glue,
    /// The shared pointer a method that takes `Rc<Self>` is handed of the object's.
    Counted,
}

impl UnsizedMethod {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Rc => "rc",
            Self::Weak => "weak",
            Self::Cell => "cell",
            Self::RefCell => "refCell",
            Self::Ref => "ref",
            Self::RefMut => "refMut",
            Self::Mutex => "mutex",
            Self::RwLock => "rwLock",
            Self::Struct => "struct",
            Self::Source => "source",
            Self::Glue => "glue",
            Self::Counted => "counted",
        }
    }

    /// What makes `std_type` again around an object, where it holds its value.
    pub fn of(std_type: StdType) -> Option<Self> {
        [
            (StdType::Rc, Self::Rc),
            (StdType::Weak, Self::Weak),
            (StdType::Cell, Self::Cell),
            (StdType::RefCell, Self::RefCell),
            (StdType::Ref, Self::Ref),
            (StdType::RefMut, Self::RefMut),
            (StdType::Mutex, Self::Mutex),
            (StdType::RwLock, Self::RwLock),
        ]
        .into_iter()
        .find(|(held, _)| *held == std_type)
        .map(|(_, method)| method)
    }
}

/// What the runtime's `Dyn` makes of a value.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DynMade {
    /// `Box<dyn Error>` of text, whose copy a worker's message carries as its text.
    TextError,
    /// What registers the layout a text error a worker's message copies keeps.
    TextErrorLayout,
    /// An object made of a `&mut` of its value, whose data is read and written through it.
    Lent,
    /// The object a struct's unsized last field holds, whose data is read and written in the
    /// struct.
    Field,
    /// An object upcast, whose data is read and written in the object it views.
    Viewed,
    /// What a method that takes an object's value by `&mut` is handed.
    Place,
    /// What a method that keeps the place of its receiver `&self` is handed.
    Kept,
}

impl DynMade {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::TextError => "textError",
            Self::TextErrorLayout => "textErrorLayout",
            Self::Lent => "lent",
            Self::Field => "field",
            Self::Viewed => "viewed",
            Self::Place => "place",
            Self::Kept => "kept",
        }
    }
}
