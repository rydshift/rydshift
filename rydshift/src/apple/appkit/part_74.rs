// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBrowser {
    /// Sets `AppKit.NSBrowser.rowHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowHeight", set))]
    pub fn set_row_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.noteHeightOfRowsWithIndexesChanged(_:inColumn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "noteHeightOfRowsWithIndexesChanged(_:inColumn:)")
    )]
    pub fn note_height_of_rows_with_indexes_changed(
        &self,
        index_set: &IndexSet,
        column_index: isize,
    ) {
        let _ = (index_set, column_index);
        match self.absent {}
    }

    /// `AppKit.NSBrowser.setDefaultColumnWidth(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setDefaultColumnWidth(_:)"))]
    pub fn set_default_column_width(&self, column_width: f64) {
        let _ = column_width;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.defaultColumnWidth()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "defaultColumnWidth()"))]
    pub fn default_column_width(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSBrowser.canDragRows(with:inColumn:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "canDragRows(with:inColumn:with:)")
    )]
    pub fn can_drag_rows(&self, row_indexes: &IndexSet, column: isize, event: &NsEvent) -> bool {
        let _ = (row_indexes, column, event);
        match self.absent {}
    }

    /// `AppKit.NSBrowser.setDraggingSourceOperationMask(_:forLocal:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDraggingSourceOperationMask(_:forLocal:)")
    )]
    pub fn set_dragging_source_operation_mask(&self, mask: &NsDragOperation, is_local: bool) {
        let _ = (mask, is_local);
        match self.absent {}
    }

    /// `AppKit.NSBrowser.allowsTypeSelect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsTypeSelect"))]
    pub fn allows_type_select(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.allowsTypeSelect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsTypeSelect", set))]
    pub fn set_allows_type_select(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSBrowser.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSBrowser.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }
}

impl NsBrowser {
    /// `AppKit.NSBrowser.editItem(at:with:select:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "editItem(at:with:select:)"))]
    pub fn edit_item(&self, index_path: &IndexPath, event: Option<&NsEvent>, select: bool) {
        let _ = (index_path, event, select);
        match self.absent {}
    }

    /// `AppKit.NSBrowser.columnConfigurationDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "columnConfigurationDidChangeNotification")
    )]
    pub fn column_configuration_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSBrowser.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsBrowser {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSBrowser.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsBrowser> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSBrowser.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsBrowser {
        main.never()
    }
}

/// `AppKit.NSBrowserCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSBrowserCell", main_actor)
)]
pub struct NsBrowserCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsBrowserCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsBrowserCell {
    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSBrowserCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsBrowserCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsBrowserCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}
