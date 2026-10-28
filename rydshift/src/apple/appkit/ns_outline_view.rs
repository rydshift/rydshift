// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSOutlineView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSOutlineView", main_actor)
)]
pub struct NsOutlineView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsOutlineView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsOutlineView {
    /// The value as a `AppKit.NSTableView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_table_view(&self) -> NsTableView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSOutlineView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsOutlineView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsOutlineView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsOutlineView {
    /// `AppKit.NSOutlineView.outlineTableColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "outlineTableColumn"))]
    pub fn outline_table_column(&self) -> Option<NsTableColumn> {
        match self.absent {}
    }

    /// Sets `AppKit.NSOutlineView.outlineTableColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "outlineTableColumn", set))]
    pub fn set_outline_table_column(&self, value: Option<&NsTableColumn>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.isExpandable(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isExpandable(_:)"))]
    pub fn is_expandable(&self, item: Option<&NsObject>) -> bool {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.numberOfChildren(ofItem:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "numberOfChildren(ofItem:)"))]
    pub fn number_of_children(&self, item: Option<&NsObject>) -> isize {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.expandItem(_:expandChildren:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "expandItem(_:expandChildren:)")
    )]
    pub fn expand_item_expand_children(&self, item: Option<&NsObject>, expand_children: bool) {
        let _ = (item, expand_children);
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.expandItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "expandItem(_:)"))]
    pub fn expand_item(&self, item: Option<&NsObject>) {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.collapseItem(_:collapseChildren:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "collapseItem(_:collapseChildren:)")
    )]
    pub fn collapse_item_collapse_children(
        &self,
        item: Option<&NsObject>,
        collapse_children: bool,
    ) {
        let _ = (item, collapse_children);
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.collapseItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "collapseItem(_:)"))]
    pub fn collapse_item(&self, item: Option<&NsObject>) {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.reloadItem(_:reloadChildren:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "reloadItem(_:reloadChildren:)")
    )]
    pub fn reload_item_reload_children(&self, item: Option<&NsObject>, reload_children: bool) {
        let _ = (item, reload_children);
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.reloadItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadItem(_:)"))]
    pub fn reload_item(&self, item: Option<&NsObject>) {
        let _ = item;
        match self.absent {}
    }
}

impl NsOutlineView {
    /// `AppKit.NSOutlineView.childIndex(forItem:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "childIndex(forItem:)"))]
    pub fn child_index(&self, item: &NsObject) -> isize {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.row(forItem:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "row(forItem:)"))]
    pub fn row(&self, item: Option<&NsObject>) -> isize {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.level(forItem:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "level(forItem:)"))]
    pub fn level_for_item(&self, item: Option<&NsObject>) -> isize {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.level(forRow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "level(forRow:)"))]
    pub fn level_for_row(&self, row: isize) -> isize {
        let _ = row;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.isItemExpanded(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isItemExpanded(_:)"))]
    pub fn is_item_expanded(&self, item: Option<&NsObject>) -> bool {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.indentationPerLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indentationPerLevel"))]
    pub fn indentation_per_level(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSOutlineView.indentationPerLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indentationPerLevel", set))]
    pub fn set_indentation_per_level(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.indentationMarkerFollowsCell`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "indentationMarkerFollowsCell")
    )]
    pub fn indentation_marker_follows_cell(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSOutlineView.indentationMarkerFollowsCell`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "indentationMarkerFollowsCell", set)
    )]
    pub fn set_indentation_marker_follows_cell(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.autoresizesOutlineColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoresizesOutlineColumn"))]
    pub fn autoresizes_outline_column(&self) -> bool {
        match self.absent {}
    }
}
