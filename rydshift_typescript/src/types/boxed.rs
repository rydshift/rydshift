//! Whether a mutable borrow of a type is a reference object that holds the place, or the object
//! the type already is, which a write through the borrow changes where it is.

use rydshift_ir::adt::Adt;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::fs::FsType;
use rydshift_ir::std_item::process::ProcessType;
use rydshift_ir::types::Type;

use super::super::index::CrateIndex;

/// The value `ty` is at run time: what a box, a `MaybeUninit`, a `ManuallyDrop` or an `UnsafeCell`
/// holds, through any number of them.
pub fn held_value(ty: &Type) -> &Type {
    if let Type::Std(
        StdType::Box | StdType::MaybeUninit | StdType::ManuallyDrop | StdType::UnsafeCell,
        held,
    ) = ty
        && let Some(held) = held.first()
    {
        return held_value(held);
    }
    ty
}

pub fn boxed_mutable_reference(pointee: &Type, index: &CrateIndex<'_>) -> bool {
    // A borrow is of what another place holds: writing through a `&mut` of one makes it borrow
    // another, and leaves what it borrowed as it is. One of what only the runtime steps or
    // writes to is never made another, and the runtime takes it through any number of borrows.
    if let Type::Reference {
        mutable,
        pointee: viewed,
    } = pointee
    {
        return !mutable || !runtime_stepped(viewed.peel_references());
    }
    // A box, `MaybeUninit`, `ManuallyDrop` and `UnsafeCell` are the value they hold, so a borrow
    // of one is a borrow of that value.
    if let Type::Std(
        StdType::Box | StdType::MaybeUninit | StdType::ManuallyDrop | StdType::UnsafeCell,
        held,
    ) = pointee.peel_references()
        && let Some(held) = held.first()
    {
        return boxed_mutable_reference(held, index);
    }
    // A function is immutable in JavaScript, so replacing one needs a reference object even
    // though calling it needs only the function the reference holds.
    if matches!(pointee.peel_references(), Type::Function { .. }) {
        return true;
    }
    // An enum of names alone is the name of its variant, which is a value and no object.
    if let Type::Adt(symbol, _, _) = pointee.peel_references()
        && index.adt(*symbol).is_some_and(Adt::is_fieldless_enum)
    {
        return true;
    }
    // Operating-system text and a path are the array of their bytes, changed where it is; what
    // a path is made of is a value.
    if let Type::Std(StdType::Path(path), _) = pointee.peel_references() {
        return !path.is_text();
    }
    !matches!(
        pointee.peel_references(),
        Type::Adt(..)
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Std(
                StdType::Vec
                    | StdType::Formatter
                    | StdType::DebugStruct
                    | StdType::DebugTuple
                    | StdType::DebugList
                    | StdType::DebugSet
                    | StdType::DebugMap
                    | StdType::Pin
                    | StdType::Context
                    | StdType::Waker
                    | StdType::SliceIter
                    | StdType::SliceIterMut
                    | StdType::Range
                    | StdType::RangeInclusive
                    | StdType::RangeFrom
                    | StdType::VecSplice
                    | StdType::Windows
                    | StdType::Chunks
                    | StdType::Chars
                    | StdType::CharIndices
                    | StdType::Bytes
                    | StdType::StrSplit
                    | StdType::SplitWhitespace
                    | StdType::Lines
                    | StdType::Peekable
                    | StdType::Iterator
                    | StdType::OptionIter
                    | StdType::HashMapIter
                    | StdType::HashMapIntoIter
                    | StdType::MapValues
                    | StdType::MapKeys
                    | StdType::MapIntoKeys
                    | StdType::MapIntoValues
                    | StdType::Iterated(_)
                    | StdType::BTreeMapRange
                    | StdType::CharToLowercase
                    | StdType::CharToUppercase
                    | StdType::HashMap
                    | StdType::HashSet
                    | StdType::BTreeMap
                    | StdType::BTreeSet
                    | StdType::VecDeque
                    | StdType::LinkedList
                    | StdType::BinaryHeap
                    | StdType::PeekMut
                    | StdType::AssertUnwindSafe
                    | StdType::HashEntry(_)
                    | StdType::BTreeEntry(_)
                    | StdType::Rc
                    | StdType::Weak
                    | StdType::Mutex
                    | StdType::Atomic
                    | StdType::MutexGuard
                    | StdType::RwLock
                    | StdType::RwLockReadGuard
                    | StdType::RwLockWriteGuard
                    | StdType::Instant
                    | StdType::SystemTime
                    | StdType::DefaultHasher
                    | StdType::RandomState
                    | StdType::BuildHasherDefault
                    | StdType::Cow
                    | StdType::RefCell
                    | StdType::OnceCell
                    | StdType::OnceLock
                    | StdType::LazyCell
                    | StdType::LazyLock
                    | StdType::Cursor
                    | StdType::BorrowedBuf
                    | StdType::BorrowedCursor
                    | StdType::Fs(
                        FsType::File
                            | FsType::OpenOptions
                            | FsType::DirBuilder
                            | FsType::Permissions
                    )
                    | StdType::Process(ProcessType::Command)
                    | StdType::IoTake
                    | StdType::BufReader
                    | StdType::BufWriter
                    | StdType::LineWriter
                    | StdType::IoChain
                    | StdType::IoEmpty
                    | StdType::IoRepeat
                    | StdType::IoSink
                    | StdType::Ref
                    | StdType::RefMut,
                _,
            )
    )
}

/// Whether `ty` is an iterator of the runtime's, or what it writes formatted text to or polls
/// with.
fn runtime_stepped(ty: &Type) -> bool {
    written_by_runtime(ty)
        || matches!(
            ty,
            Type::Std(
                StdType::Waker
                    | StdType::DefaultHasher
                    | StdType::SliceIter
                    | StdType::SliceIterMut
                    | StdType::Range
                    | StdType::RangeInclusive
                    | StdType::RangeFrom
                    | StdType::VecSplice
                    | StdType::Windows
                    | StdType::Chunks
                    | StdType::Chars
                    | StdType::CharIndices
                    | StdType::Bytes
                    | StdType::StrSplit
                    | StdType::SplitWhitespace
                    | StdType::Lines
                    | StdType::Peekable
                    | StdType::Iterator
                    | StdType::OptionIter
                    | StdType::HashMapIter
                    | StdType::HashMapIntoIter
                    | StdType::MapValues
                    | StdType::MapKeys
                    | StdType::MapIntoKeys
                    | StdType::MapIntoValues
                    | StdType::Iterated(_)
                    | StdType::BTreeMapRange
                    | StdType::CharToLowercase
                    | StdType::CharToUppercase,
                _,
            )
        )
}

/// Whether `ty` is what the runtime lends to a call and no place of the program's holds, so a
/// mutable borrow of it is that object in generic code too.
pub fn written_by_runtime(ty: &Type) -> bool {
    matches!(
        ty,
        Type::Std(
            StdType::Formatter
                | StdType::DebugStruct
                | StdType::DebugTuple
                | StdType::DebugList
                | StdType::DebugSet
                | StdType::DebugMap
                | StdType::Context,
            _,
        )
    )
}
