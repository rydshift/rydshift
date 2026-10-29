// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTableView.DraggingDestinationFeedbackStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTableView.DraggingDestinationFeedbackStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTableViewDraggingDestinationFeedbackStyle(pub isize);

impl NsTableViewDraggingDestinationFeedbackStyle {
    /// `AppKit.NSTableView.DraggingDestinationFeedbackStyle.none`.
    pub const NONE: NsTableViewDraggingDestinationFeedbackStyle =
        NsTableViewDraggingDestinationFeedbackStyle(-1);

    /// `AppKit.NSTableView.DraggingDestinationFeedbackStyle.regular`.
    pub const REGULAR: NsTableViewDraggingDestinationFeedbackStyle =
        NsTableViewDraggingDestinationFeedbackStyle(0);

    /// `AppKit.NSTableView.DraggingDestinationFeedbackStyle.sourceList`.
    pub const SOURCE_LIST: NsTableViewDraggingDestinationFeedbackStyle =
        NsTableViewDraggingDestinationFeedbackStyle(1);

    /// `AppKit.NSTableView.DraggingDestinationFeedbackStyle.gap`.
    pub const GAP: NsTableViewDraggingDestinationFeedbackStyle =
        NsTableViewDraggingDestinationFeedbackStyle(2);
}

/// `AppKit.NSTableView.DropOperation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTableView.DropOperation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTableViewDropOperation(pub usize);

impl NsTableViewDropOperation {
    /// `AppKit.NSTableView.DropOperation.on`.
    pub const ON: NsTableViewDropOperation = NsTableViewDropOperation(0);

    /// `AppKit.NSTableView.DropOperation.above`.
    pub const ABOVE: NsTableViewDropOperation = NsTableViewDropOperation(1);
}

/// `AppKit.NSTableView.GridLineStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTableView.GridLineStyle", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTableViewGridLineStyle(pub usize);

impl std::ops::BitOr for NsTableViewGridLineStyle {
    type Output = NsTableViewGridLineStyle;

    fn bitor(self, other: NsTableViewGridLineStyle) -> NsTableViewGridLineStyle {
        NsTableViewGridLineStyle(self.0 | other.0)
    }
}

impl NsTableViewGridLineStyle {
    /// `AppKit.NSTableView.GridLineStyle.solidVerticalGridLineMask`.
    pub const SOLID_VERTICAL_GRID_LINE_MASK: NsTableViewGridLineStyle = NsTableViewGridLineStyle(1);

    /// `AppKit.NSTableView.GridLineStyle.solidHorizontalGridLineMask`.
    pub const SOLID_HORIZONTAL_GRID_LINE_MASK: NsTableViewGridLineStyle =
        NsTableViewGridLineStyle(2);

    /// `AppKit.NSTableView.GridLineStyle.dashedHorizontalGridLineMask`.
    pub const DASHED_HORIZONTAL_GRID_LINE_MASK: NsTableViewGridLineStyle =
        NsTableViewGridLineStyle(8);
}

/// `AppKit.NSTableViewRowAction`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTableViewRowAction"))]
pub struct NsTableViewRowAction {
    pub(crate) absent: Absent,
}

impl Clone for NsTableViewRowAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTableViewRowAction {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTableViewRowAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTableViewRowAction> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTableViewRowAction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTableViewRowAction {
    /// `AppKit.NSTableViewRowAction.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> NsTableViewRowActionStyle {
        match self.absent {}
    }

    /// `AppKit.NSTableViewRowAction.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableViewRowAction.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableViewRowAction.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableViewRowAction.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableViewRowAction.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableViewRowAction.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableViewRowAction.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTableViewRowAction {
        platform.never()
    }
}

/// `AppKit.NSTableView.RowActionEdge`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTableView.RowActionEdge")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTableViewRowActionEdge(pub isize);

impl NsTableViewRowActionEdge {
    /// `AppKit.NSTableView.RowActionEdge.leading`.
    pub const LEADING: NsTableViewRowActionEdge = NsTableViewRowActionEdge(0);

    /// `AppKit.NSTableView.RowActionEdge.trailing`.
    pub const TRAILING: NsTableViewRowActionEdge = NsTableViewRowActionEdge(1);
}

/// `AppKit.NSTableViewRowAction.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTableViewRowAction.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTableViewRowActionStyle(pub isize);

impl NsTableViewRowActionStyle {
    /// `AppKit.NSTableViewRowAction.Style.regular`.
    pub const REGULAR: NsTableViewRowActionStyle = NsTableViewRowActionStyle(0);

    /// `AppKit.NSTableViewRowAction.Style.destructive`.
    pub const DESTRUCTIVE: NsTableViewRowActionStyle = NsTableViewRowActionStyle(1);
}

/// `AppKit.NSTableView.RowSizeStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTableView.RowSizeStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTableViewRowSizeStyle(pub isize);

impl NsTableViewRowSizeStyle {
    /// `AppKit.NSTableView.RowSizeStyle.default`.
    pub const DEFAULT: NsTableViewRowSizeStyle = NsTableViewRowSizeStyle(-1);

    /// `AppKit.NSTableView.RowSizeStyle.custom`.
    pub const CUSTOM: NsTableViewRowSizeStyle = NsTableViewRowSizeStyle(0);

    /// `AppKit.NSTableView.RowSizeStyle.small`.
    pub const SMALL: NsTableViewRowSizeStyle = NsTableViewRowSizeStyle(1);

    /// `AppKit.NSTableView.RowSizeStyle.medium`.
    pub const MEDIUM: NsTableViewRowSizeStyle = NsTableViewRowSizeStyle(2);

    /// `AppKit.NSTableView.RowSizeStyle.large`.
    pub const LARGE: NsTableViewRowSizeStyle = NsTableViewRowSizeStyle(3);
}
