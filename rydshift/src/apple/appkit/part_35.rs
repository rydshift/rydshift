// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplicationWindowListOptions {
    /// `AppKit.NSApplication.WindowListOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: isize) -> NsApplicationWindowListOptions {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSApplication.WindowListOptions.orderedFrontToBack`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "orderedFrontToBack", main_actor)
    )]
    pub fn ordered_front_to_back(main: MainThread) -> NsApplicationWindowListOptions {
        main.never()
    }
}

/// `AppKit.NSArrayController`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSArrayController"))]
pub struct NsArrayController {
    pub(crate) absent: Absent,
}

impl Clone for NsArrayController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsArrayController {
    /// The value as a `AppKit.NSObjectController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object_controller(&self) -> NsObjectController {
        match self.absent {}
    }

    /// The value as a `AppKit.NSController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_controller(&self) -> NsController {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSArrayController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsArrayController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsArrayController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsArrayController {
    /// `AppKit.NSArrayController.rearrangeObjects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rearrangeObjects()"))]
    pub fn rearrange_objects(&self) {
        match self.absent {}
    }

    /// `AppKit.NSArrayController.automaticallyRearrangesObjects`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyRearrangesObjects")
    )]
    pub fn automatically_rearranges_objects(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSArrayController.automaticallyRearrangesObjects`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyRearrangesObjects", set)
    )]
    pub fn set_automatically_rearranges_objects(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.automaticRearrangementKeyPaths`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticRearrangementKeyPaths")
    )]
    pub fn automatic_rearrangement_key_paths(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `AppKit.NSArrayController.didChangeArrangementCriteria()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "didChangeArrangementCriteria()")
    )]
    pub fn did_change_arrangement_criteria(&self) {
        match self.absent {}
    }

    /// `AppKit.NSArrayController.sortDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sortDescriptors"))]
    pub fn sort_descriptors(&self) -> Vec<NsSortDescriptor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSArrayController.sortDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sortDescriptors", set))]
    pub fn set_sort_descriptors(&self, value: &[&NsSortDescriptor]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.filterPredicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filterPredicate"))]
    pub fn filter_predicate(&self) -> Option<NsPredicate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSArrayController.filterPredicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filterPredicate", set))]
    pub fn set_filter_predicate(&self, value: Option<&NsPredicate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.clearsFilterPredicateOnInsertion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "clearsFilterPredicateOnInsertion")
    )]
    pub fn clears_filter_predicate_on_insertion(&self) -> bool {
        match self.absent {}
    }
}

impl NsArrayController {
    /// Sets `AppKit.NSArrayController.clearsFilterPredicateOnInsertion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "clearsFilterPredicateOnInsertion", set)
    )]
    pub fn set_clears_filter_predicate_on_insertion(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.avoidsEmptySelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "avoidsEmptySelection"))]
    pub fn avoids_empty_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSArrayController.avoidsEmptySelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "avoidsEmptySelection", set))]
    pub fn set_avoids_empty_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.preservesSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preservesSelection"))]
    pub fn preserves_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSArrayController.preservesSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preservesSelection", set))]
    pub fn set_preserves_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.selectsInsertedObjects`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectsInsertedObjects"))]
    pub fn selects_inserted_objects(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSArrayController.selectsInsertedObjects`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectsInsertedObjects", set)
    )]
    pub fn set_selects_inserted_objects(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.alwaysUsesMultipleValuesMarker`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alwaysUsesMultipleValuesMarker")
    )]
    pub fn always_uses_multiple_values_marker(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSArrayController.alwaysUsesMultipleValuesMarker`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alwaysUsesMultipleValuesMarker", set)
    )]
    pub fn set_always_uses_multiple_values_marker(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.setSelectionIndexes(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelectionIndexes(_:)"))]
    pub fn set_selection_indexes(&self, indexes: &IndexSet) -> bool {
        let _ = indexes;
        match self.absent {}
    }
}
