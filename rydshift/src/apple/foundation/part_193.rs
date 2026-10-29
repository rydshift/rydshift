// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsOrderedCollectionDifference {
    /// `Foundation.NSOrderedCollectionDifference.init(changes:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(changes:)"))]
    pub fn with_changes(
        platform: Platform,
        changes: &[&NsOrderedCollectionChange],
    ) -> NsOrderedCollectionDifference {
        let _ = changes;
        platform.never()
    }

    /// `Foundation.NSOrderedCollectionDifference.init(insert:insertedObjects:remove:removedObjects:additionalChanges:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(insert:insertedObjects:remove:removedObjects:additionalChanges:)"
        )
    )]
    pub fn with_insert_inserted_objects_remove_removed_objects_additional_changes(
        platform: Platform,
        inserts: &IndexSet,
        inserted_objects: Option<&[&NsObject]>,
        removes: &IndexSet,
        removed_objects: Option<&[&NsObject]>,
        changes: &[&NsOrderedCollectionChange],
    ) -> NsOrderedCollectionDifference {
        let _ = (inserts, inserted_objects, removes, removed_objects, changes);
        platform.never()
    }

    /// `Foundation.NSOrderedCollectionDifference.init(insert:insertedObjects:remove:removedObjects:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(insert:insertedObjects:remove:removedObjects:)")
    )]
    pub fn with_insert_inserted_objects_remove_removed_objects(
        platform: Platform,
        inserts: &IndexSet,
        inserted_objects: Option<&[&NsObject]>,
        removes: &IndexSet,
        removed_objects: Option<&[&NsObject]>,
    ) -> NsOrderedCollectionDifference {
        let _ = (inserts, inserted_objects, removes, removed_objects);
        platform.never()
    }

    /// `Foundation.NSOrderedCollectionDifference.insertions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "insertions"))]
    pub fn insertions(&self) -> Vec<NsOrderedCollectionChange> {
        match self.absent {}
    }

    /// `Foundation.NSOrderedCollectionDifference.removals`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "removals"))]
    pub fn removals(&self) -> Vec<NsOrderedCollectionChange> {
        match self.absent {}
    }

    /// `Foundation.NSOrderedCollectionDifference.hasChanges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasChanges"))]
    pub fn has_changes(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSOrderedCollectionDifference.inverse()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "inverse()"))]
    pub fn inverse(&self) -> NsOrderedCollectionDifference {
        match self.absent {}
    }

    /// `Foundation.NSOrderedCollectionDifference.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsOrderedCollectionDifference {
        platform.never()
    }
}

/// `Foundation.NSOrderedCollectionDifferenceCalculationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        raw = "Foundation.NSOrderedCollectionDifferenceCalculationOptions",
        options
    )
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsOrderedCollectionDifferenceCalculationOptions(pub usize);

impl std::ops::BitOr for NsOrderedCollectionDifferenceCalculationOptions {
    type Output = NsOrderedCollectionDifferenceCalculationOptions;

    fn bitor(
        self,
        other: NsOrderedCollectionDifferenceCalculationOptions,
    ) -> NsOrderedCollectionDifferenceCalculationOptions {
        NsOrderedCollectionDifferenceCalculationOptions(self.0 | other.0)
    }
}

impl NsOrderedCollectionDifferenceCalculationOptions {
    /// `Foundation.NSOrderedCollectionDifferenceCalculationOptions.omitInsertedObjects`.
    pub const OMIT_INSERTED_OBJECTS: NsOrderedCollectionDifferenceCalculationOptions =
        NsOrderedCollectionDifferenceCalculationOptions(1);

    /// `Foundation.NSOrderedCollectionDifferenceCalculationOptions.omitRemovedObjects`.
    pub const OMIT_REMOVED_OBJECTS: NsOrderedCollectionDifferenceCalculationOptions =
        NsOrderedCollectionDifferenceCalculationOptions(2);

    /// `Foundation.NSOrderedCollectionDifferenceCalculationOptions.inferMoves`.
    pub const INFER_MOVES: NsOrderedCollectionDifferenceCalculationOptions =
        NsOrderedCollectionDifferenceCalculationOptions(4);
}

/// `Foundation.NSOrderedSet`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSOrderedSet"))]
pub struct NsOrderedSet {
    pub(crate) absent: Absent,
}

impl Clone for NsOrderedSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsOrderedSet {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSOrderedSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsOrderedSet> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsOrderedSet) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsOrderedSet {
    /// `Foundation.NSOrderedSet.makeIterator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeIterator()"))]
    pub fn make_iterator(&self) -> NsFastEnumerationIterator {
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.underestimatedCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "underestimatedCount"))]
    pub fn underestimated_count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.filtered(using:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "filtered(using:)"))]
    pub fn filtered(&self, p: &NsPredicate) -> NsOrderedSet {
        let _ = p;
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.removeObserver(_:forKeyPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeObserver(_:forKeyPath:)")
    )]
    pub fn remove_observer(&self, observer: &NsObject, key_path: &str) {
        let _ = (observer, key_path);
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.count`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "count"))]
    pub fn count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.index(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(of:)"))]
    pub fn index_(&self, object: &NsObject) -> isize {
        let _ = object;
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsOrderedSet {
        platform.never()
    }

    /// `Foundation.NSOrderedSet.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsOrderedSet> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSOrderedSet.isEqual(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEqual(to:)"))]
    pub fn is_equal(&self, other: &NsOrderedSet) -> bool {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.NSOrderedSet.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, object: &NsObject) -> bool {
        let _ = object;
        match self.absent {}
    }
}
