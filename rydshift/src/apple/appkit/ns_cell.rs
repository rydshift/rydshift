// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSCell`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSCell", main_actor))]
pub struct NsCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCell {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsCell {
    /// `AppKit.NSCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsCell {
        main.never()
    }

    /// `AppKit.NSCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSCell.prefersTrackingUntilMouseUp`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "prefersTrackingUntilMouseUp")
    )]
    pub fn prefers_tracking_until_mouse_up(main: MainThread) -> bool {
        main.never()
    }

    /// `AppKit.NSCell.controlView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "controlView"))]
    pub fn control_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.controlView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "controlView", set))]
    pub fn set_control_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> NsCellCellType {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type", set))]
    pub fn set_type(&self, value: NsCellCellType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> NsControlStateValue {
        match self.absent {}
    }
}

impl NsCell {
    /// Sets `AppKit.NSCell.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state", set))]
    pub fn set_state(&self, value: &NsControlStateValue) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag"))]
    pub fn tag(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.tag`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tag", set))]
    pub fn set_tag(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.isOpaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOpaque"))]
    pub fn is_opaque(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.sendAction(on:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sendAction(on:)"))]
    pub fn send_action(&self, mask: NsEventEventTypeMask) -> isize {
        let _ = mask;
        match self.absent {}
    }

    /// `AppKit.NSCell.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous"))]
    pub fn is_continuous(&self) -> bool {
        match self.absent {}
    }
}
