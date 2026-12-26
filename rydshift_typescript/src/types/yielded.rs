//! What each iterator of the standard library's yields.

use rydshift_ir::std_item::StdType;
use rydshift_ir::types::{Ty, Type, Tys};

/// What an iterator of the standard library's, or an object of `Iterator`, yields.
pub(crate) fn yielded(ty: &Type) -> Option<Type> {
    let lent = |part: &Type| Type::Reference {
        mutable: false,
        pointee: Ty::new(part.clone()),
    };
    if let Type::TraitObject(object) = ty {
        return object.iterator_item().cloned();
    }
    let Type::Std(standard, arguments) = ty else {
        return None;
    };
    let first = arguments.first();
    let pairs = |each: &dyn Fn(&Type) -> Type| {
        Type::Tuple(Tys::new(arguments.iter().take(2).map(each).collect()))
    };
    if matches!(
        standard,
        StdType::Iterator
            | StdType::Iterated(_)
            | StdType::Peekable
            | StdType::VecSplice
            | StdType::MapIntoKeys
    ) {
        first.cloned()
    } else if matches!(
        standard,
        StdType::SliceIter | StdType::OptionIter | StdType::MapKeys
    ) {
        first.map(lent)
    } else if *standard == StdType::SliceIterMut {
        first.map(|part| Type::Reference {
            mutable: true,
            pointee: Ty::new(part.clone()),
        })
    } else if *standard == StdType::MapValues {
        arguments.get(1).map(lent)
    } else if *standard == StdType::MapIntoValues {
        arguments.get(1).cloned()
    } else if matches!(standard, StdType::HashMapIter | StdType::BTreeMapRange) {
        Some(pairs(&lent))
    } else if *standard == StdType::HashMapIntoIter {
        Some(pairs(&Type::clone))
    } else if matches!(standard, StdType::Windows | StdType::Chunks) {
        first.map(|element| lent(&Type::Slice(Ty::new(element.clone()))))
    } else {
        None
    }
}
