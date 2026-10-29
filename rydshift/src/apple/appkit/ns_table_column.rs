// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTableColumn`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTableColumn", main_actor)
)]
pub struct NsTableColumn {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTableColumn {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTableColumn {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTableColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTableColumn> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTableColumn) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTableColumn {
    /// `AppKit.NSTableColumn.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        main: MainThread,
        identifier: &NsUserInterfaceItemIdentifier,
    ) -> NsTableColumn {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSTableColumn.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsTableColumn {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTableColumn.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> NsUserInterfaceItemIdentifier {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableColumn.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: &NsUserInterfaceItemIdentifier) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableColumn.tableView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableView"))]
    pub fn table_view(&self) -> Option<NsTableView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableColumn.tableView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableView", set))]
    pub fn set_table_view(&self, value: Option<&NsTableView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableColumn.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width"))]
    pub fn width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableColumn.width`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "width", set))]
    pub fn set_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableColumn.minWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minWidth"))]
    pub fn min_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableColumn.minWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minWidth", set))]
    pub fn set_min_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTableColumn {
    /// `AppKit.NSTableColumn.maxWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxWidth"))]
    pub fn max_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableColumn.maxWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maxWidth", set))]
    pub fn set_max_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableColumn.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableColumn.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableColumn.headerCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerCell"))]
    pub fn header_cell(&self) -> NsTableHeaderCell {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableColumn.headerCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerCell", set))]
    pub fn set_header_cell(&self, value: &NsTableHeaderCell) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableColumn.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableColumn.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable", set))]
    pub fn set_is_editable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableColumn.sizeToFit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeToFit()"))]
    pub fn size_to_fit(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTableColumn.sortDescriptorPrototype`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sortDescriptorPrototype"))]
    pub fn sort_descriptor_prototype(&self) -> Option<NsSortDescriptor> {
        match self.absent {}
    }
}
