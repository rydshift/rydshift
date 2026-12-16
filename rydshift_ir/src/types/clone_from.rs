//! Which `clone_from` the standard library gives a type: the provided one, or one of its own.

use crate::std_item::StdType;
use crate::std_item::path::PathType;

use super::Type;

/// The `clone_from` of a type's standard impl of `Clone`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StdCloneFrom {
    /// The provided one, `*self = source.clone()`, which drops what the clone replaces.
    Provided,
    /// Its own, which hands each value it holds to that value's `clone_from`, or drops what it
    /// cuts by its elements' glue.
    Own,
    /// Its own, which replaces the whole value where the two differ in kind, as `Option`'s does
    /// where one is `None`, and drops what it replaced.
    OwnReplacing,
}

impl Type {
    /// The `clone_from` of the standard library's impl of `Clone` for the type, or the provided
    /// one where the impl is not the standard library's.
    pub fn std_clone_from(&self) -> StdCloneFrom {
        match self {
            Type::Array { .. } => StdCloneFrom::Own,
            Type::Std(StdType::Option | StdType::Result | StdType::Cow, _) => {
                StdCloneFrom::OwnReplacing
            }
            Type::Std(kind, _) if writes_clone_from(kind) => StdCloneFrom::Own,
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_) => StdCloneFrom::Provided,
        }
    }
}

/// Whether the standard library's impl of `Clone` for `kind` writes a `clone_from` that replaces
/// nothing whole.
fn writes_clone_from(kind: &StdType) -> bool {
    matches!(
        kind,
        StdType::Vec
            | StdType::String
            | StdType::Box
            | StdType::VecDeque
            | StdType::LinkedList
            | StdType::BinaryHeap
            | StdType::HashMap
            | StdType::HashSet
            | StdType::RefCell
            | StdType::Cursor
            | StdType::Waker
            | StdType::LocalWaker
            | StdType::Reverse
            | StdType::Path(PathType::PathBuf | PathType::OsString)
    )
}
