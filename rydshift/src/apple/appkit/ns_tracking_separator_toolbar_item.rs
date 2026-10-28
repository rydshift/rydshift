// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTrackingSeparatorToolbarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTrackingSeparatorToolbarItem", main_actor)
)]
pub struct NsTrackingSeparatorToolbarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTrackingSeparatorToolbarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTrackingSeparatorToolbarItem {
    /// The value as a `AppKit.NSToolbarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_toolbar_item(&self) -> NsToolbarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTrackingSeparatorToolbarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTrackingSeparatorToolbarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTrackingSeparatorToolbarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTrackingSeparatorToolbarItem {
    /// `AppKit.NSTrackingSeparatorToolbarItem.init(identifier:splitView:dividerIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(identifier:splitView:dividerIndex:)")
    )]
    pub fn with_identifier_split_view_divider_index(
        main: MainThread,
        identifier: &NsToolbarItemIdentifier,
        split_view: &NsSplitView,
        divider_index: isize,
    ) -> NsTrackingSeparatorToolbarItem {
        let _ = (identifier, split_view, divider_index);
        main.never()
    }

    /// `AppKit.NSTrackingSeparatorToolbarItem.splitView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "splitView"))]
    pub fn split_view(&self) -> NsSplitView {
        match self.absent {}
    }

    /// Sets `AppKit.NSTrackingSeparatorToolbarItem.splitView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "splitView", set))]
    pub fn set_split_view(&self, value: &NsSplitView) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTrackingSeparatorToolbarItem.dividerIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dividerIndex"))]
    pub fn divider_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSTrackingSeparatorToolbarItem.dividerIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dividerIndex", set))]
    pub fn set_divider_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTrackingSeparatorToolbarItem.init(itemIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(itemIdentifier:)"))]
    pub fn with_item_identifier(
        main: MainThread,
        item_identifier: &NsToolbarItemIdentifier,
    ) -> NsTrackingSeparatorToolbarItem {
        let _ = item_identifier;
        main.never()
    }

    /// `AppKit.NSTrackingSeparatorToolbarItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTrackingSeparatorToolbarItem {
        main.never()
    }
}

/// `AppKit.NSTreeController`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTreeController"))]
pub struct NsTreeController {
    pub(crate) absent: Absent,
}

impl Clone for NsTreeController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTreeController {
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

    /// The value, where `object` is a `AppKit.NSTreeController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTreeController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTreeController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
