// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTreeController {
    /// `AppKit.NSTreeController.rearrangeObjects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rearrangeObjects()"))]
    pub fn rearrange_objects(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTreeController.arrangedObjects`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrangedObjects"))]
    pub fn arranged_objects(&self) -> NsTreeNode {
        match self.absent {}
    }

    /// `AppKit.NSTreeController.childrenKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "childrenKeyPath"))]
    pub fn children_key_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTreeController.childrenKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "childrenKeyPath", set))]
    pub fn set_children_key_path(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.countKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "countKeyPath"))]
    pub fn count_key_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTreeController.countKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "countKeyPath", set))]
    pub fn set_count_key_path(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.leafKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leafKeyPath"))]
    pub fn leaf_key_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTreeController.leafKeyPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leafKeyPath", set))]
    pub fn set_leaf_key_path(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.sortDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sortDescriptors"))]
    pub fn sort_descriptors(&self) -> Vec<NsSortDescriptor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTreeController.sortDescriptors`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sortDescriptors", set))]
    pub fn set_sort_descriptors(&self, value: &[&NsSortDescriptor]) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTreeController {
    /// `AppKit.NSTreeController.canInsert`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canInsert"))]
    pub fn can_insert(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTreeController.canInsertChild`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canInsertChild"))]
    pub fn can_insert_child(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTreeController.canAddChild`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canAddChild"))]
    pub fn can_add_child(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTreeController.insert(_:atArrangedObjectIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insert(_:atArrangedObjectIndexPath:)")
    )]
    pub fn insert_at_arranged_object_index_path(
        &self,
        object: Option<&NsObject>,
        index_path: &IndexPath,
    ) {
        let _ = (object, index_path);
        match self.absent {}
    }

    /// `AppKit.NSTreeController.insert(_:atArrangedObjectIndexPaths:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insert(_:atArrangedObjectIndexPaths:)")
    )]
    pub fn insert_at_arranged_object_index_paths(
        &self,
        objects: &[&NsObject],
        index_paths: &[&IndexPath],
    ) {
        let _ = (objects, index_paths);
        match self.absent {}
    }

    /// `AppKit.NSTreeController.removeObject(atArrangedObjectIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeObject(atArrangedObjectIndexPath:)")
    )]
    pub fn remove_object(&self, index_path: &IndexPath) {
        let _ = index_path;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.removeObjects(atArrangedObjectIndexPaths:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeObjects(atArrangedObjectIndexPaths:)")
    )]
    pub fn remove_objects(&self, index_paths: &[&IndexPath]) {
        let _ = index_paths;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.avoidsEmptySelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "avoidsEmptySelection"))]
    pub fn avoids_empty_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTreeController.avoidsEmptySelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "avoidsEmptySelection", set))]
    pub fn set_avoids_empty_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.preservesSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preservesSelection"))]
    pub fn preserves_selection(&self) -> bool {
        match self.absent {}
    }
}

impl NsTreeController {
    /// Sets `AppKit.NSTreeController.preservesSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preservesSelection", set))]
    pub fn set_preserves_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.selectsInsertedObjects`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectsInsertedObjects"))]
    pub fn selects_inserted_objects(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTreeController.selectsInsertedObjects`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectsInsertedObjects", set)
    )]
    pub fn set_selects_inserted_objects(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.alwaysUsesMultipleValuesMarker`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alwaysUsesMultipleValuesMarker")
    )]
    pub fn always_uses_multiple_values_marker(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTreeController.alwaysUsesMultipleValuesMarker`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alwaysUsesMultipleValuesMarker", set)
    )]
    pub fn set_always_uses_multiple_values_marker(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.setSelectionIndexPaths(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelectionIndexPaths(_:)"))]
    pub fn set_selection_index_paths(&self, index_paths: &[&IndexPath]) -> bool {
        let _ = index_paths;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.selectionIndexPaths`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionIndexPaths"))]
    pub fn selection_index_paths(&self) -> Vec<IndexPath> {
        match self.absent {}
    }

    /// `AppKit.NSTreeController.setSelectionIndexPath(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelectionIndexPath(_:)"))]
    pub fn set_selection_index_path(&self, index_path: Option<&IndexPath>) -> bool {
        let _ = index_path;
        match self.absent {}
    }

    /// `AppKit.NSTreeController.selectionIndexPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionIndexPath"))]
    pub fn selection_index_path(&self) -> Option<IndexPath> {
        match self.absent {}
    }

    /// `AppKit.NSTreeController.addSelectionIndexPaths(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addSelectionIndexPaths(_:)"))]
    pub fn add_selection_index_paths(&self, index_paths: &[&IndexPath]) -> bool {
        let _ = index_paths;
        match self.absent {}
    }
}
