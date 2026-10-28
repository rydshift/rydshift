// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsArrayController {
    /// `AppKit.NSArrayController.selectionIndexes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionIndexes"))]
    pub fn selection_indexes(&self) -> IndexSet {
        match self.absent {}
    }

    /// `AppKit.NSArrayController.setSelectionIndex(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelectionIndex(_:)"))]
    pub fn set_selection_index(&self, index: isize) -> bool {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.selectionIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionIndex"))]
    pub fn selection_index(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSArrayController.addSelectionIndexes(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addSelectionIndexes(_:)"))]
    pub fn add_selection_indexes(&self, indexes: &IndexSet) -> bool {
        let _ = indexes;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.removeSelectionIndexes(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeSelectionIndexes(_:)"))]
    pub fn remove_selection_indexes(&self, indexes: &IndexSet) -> bool {
        let _ = indexes;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.setSelectedObjects(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelectedObjects(_:)"))]
    pub fn set_selected_objects(&self, objects: &[&NsObject]) -> bool {
        let _ = objects;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.addSelectedObjects(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addSelectedObjects(_:)"))]
    pub fn add_selected_objects(&self, objects: &[&NsObject]) -> bool {
        let _ = objects;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.removeSelectedObjects(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeSelectedObjects(_:)"))]
    pub fn remove_selected_objects(&self, objects: &[&NsObject]) -> bool {
        let _ = objects;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.canInsert`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canInsert"))]
    pub fn can_insert(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSArrayController.canSelectNext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canSelectNext"))]
    pub fn can_select_next(&self) -> bool {
        match self.absent {}
    }
}

impl NsArrayController {
    /// `AppKit.NSArrayController.canSelectPrevious`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canSelectPrevious"))]
    pub fn can_select_previous(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSArrayController.addObject(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addObject(_:)"))]
    pub fn add_object(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.add(contentsOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "add(contentsOf:)"))]
    pub fn add_(&self, objects: &[&NsObject]) {
        let _ = objects;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.insert(_:atArrangedObjectIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insert(_:atArrangedObjectIndex:)")
    )]
    pub fn insert_at_arranged_object_index(&self, object: &NsObject, index: isize) {
        let _ = (object, index);
        match self.absent {}
    }

    /// `AppKit.NSArrayController.insert(contentsOf:atArrangedObjectIndexes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insert(contentsOf:atArrangedObjectIndexes:)")
    )]
    pub fn insert_contents_of_at_arranged_object_indexes(
        &self,
        objects: &[&NsObject],
        indexes: &IndexSet,
    ) {
        let _ = (objects, indexes);
        match self.absent {}
    }

    /// `AppKit.NSArrayController.remove(atArrangedObjectIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "remove(atArrangedObjectIndex:)")
    )]
    pub fn remove_at_arranged_object_index(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.remove(atArrangedObjectIndexes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "remove(atArrangedObjectIndexes:)")
    )]
    pub fn remove_at_arranged_object_indexes(&self, indexes: &IndexSet) {
        let _ = indexes;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.removeObject(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObject(_:)"))]
    pub fn remove_object(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.remove(contentsOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(contentsOf:)"))]
    pub fn remove_contents_of(&self, objects: &[&NsObject]) {
        let _ = objects;
        match self.absent {}
    }

    /// `AppKit.NSArrayController.init(content:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(content:)"))]
    pub fn with_content(platform: Platform, content: Option<&NsObject>) -> NsArrayController {
        let _ = content;
        platform.never()
    }
}

impl NsArrayController {
    /// `AppKit.NSArrayController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsArrayController> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSArrayController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsArrayController {
        platform.never()
    }
}

/// `Foundation.NSAttributedString.DocumentAttributeKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.DocumentAttributeKey")
)]
pub struct NsAttributedStringDocumentAttributeKey {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringDocumentAttributeKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
