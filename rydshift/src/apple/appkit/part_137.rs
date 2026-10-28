// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsControl {
    /// Sets `AppKit.NSControl.cell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cell", set))]
    pub fn set_cell(&self, value: Option<&NsCell>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.selectedCell()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectedCell()"))]
    pub fn selected_cell(&self) -> Option<NsCell> {
        match self.absent {}
    }

    /// `AppKit.NSControl.selectedTag()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectedTag()"))]
    pub fn selected_tag(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSControl.updateCell(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateCell(_:)"))]
    pub fn update_cell(&self, cell: &NsCell) {
        let _ = cell;
        match self.absent {}
    }

    /// `AppKit.NSControl.updateCellInside(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateCellInside(_:)"))]
    pub fn update_cell_inside(&self, cell: &NsCell) {
        let _ = cell;
        match self.absent {}
    }

    /// `AppKit.NSControl.drawCellInside(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawCellInside(_:)"))]
    pub fn draw_cell_inside(&self, cell: &NsCell) {
        let _ = cell;
        match self.absent {}
    }

    /// `AppKit.NSControl.drawCell(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawCell(_:)"))]
    pub fn draw_cell(&self, cell: &NsCell) {
        let _ = cell;
        match self.absent {}
    }

    /// `AppKit.NSControl.selectCell(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectCell(_:)"))]
    pub fn select_cell(&self, cell: &NsCell) {
        let _ = cell;
        match self.absent {}
    }

    /// `AppKit.NSControl.textDidBeginEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidBeginEditingNotification")
    )]
    pub fn text_did_begin_editing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSControl.textDidEndEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidEndEditingNotification")
    )]
    pub fn text_did_end_editing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}

impl NsControl {
    /// `AppKit.NSControl.textDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidChangeNotification")
    )]
    pub fn text_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSControl.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsControl {
        main.never()
    }
}

/// `AppKit.NSControl.ImagePosition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSControl.ImagePosition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsControlImagePosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "noImage"))]
    NoImage,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "imageOnly"))]
    ImageOnly,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "imageLeft"))]
    ImageLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "imageRight"))]
    ImageRight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "imageBelow"))]
    ImageBelow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "imageAbove"))]
    ImageAbove,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "imageOverlaps"))]
    ImageOverlaps,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "imageLeading"))]
    ImageLeading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "imageTrailing"))]
    ImageTrailing,
}

/// `AppKit.NSControl.StateValue`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSControl.StateValue")
)]
pub struct NsControlStateValue {
    pub(crate) absent: Absent,
}

impl Clone for NsControlStateValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsControlStateValue {
    /// `AppKit.NSControl.StateValue.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: isize) -> NsControlStateValue {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSControl.StateValue.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: isize) -> NsControlStateValue {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSControl.StateValue.mixed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mixed", main_actor))]
    pub fn mixed(main: MainThread) -> NsControlStateValue {
        main.never()
    }

    /// `AppKit.NSControl.StateValue.off`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "off", main_actor))]
    pub fn off(main: MainThread) -> NsControlStateValue {
        main.never()
    }

    /// `AppKit.NSControl.StateValue.on`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "on", main_actor))]
    pub fn on(main: MainThread) -> NsControlStateValue {
        main.never()
    }
}

/// `AppKit.NSControlTint`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSControlTint"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsControlTint {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "defaultControlTint"))]
    DefaultControlTint,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "blueControlTint"))]
    BlueControlTint,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "graphiteControlTint"))]
    GraphiteControlTint,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "clearControlTint"))]
    ClearControlTint,
}

/// `AppKit.NSController`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSController"))]
pub struct NsController {
    pub(crate) absent: Absent,
}

impl Clone for NsController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
