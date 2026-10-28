// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSegmentedCell {
    /// `AppKit.NSSegmentedCell.isEnabled(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEnabled(forSegment:)"))]
    pub fn is_enabled(&self, segment: isize) -> bool {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.setMenu(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setMenu(_:forSegment:)"))]
    pub fn set_menu(&self, menu: Option<&NsMenu>, segment: isize) {
        let _ = (menu, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.menu(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "menu(forSegment:)"))]
    pub fn menu(&self, segment: isize) -> Option<NsMenu> {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.setToolTip(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setToolTip(_:forSegment:)"))]
    pub fn set_tool_tip(&self, tool_tip: Option<&str>, segment: isize) {
        let _ = (tool_tip, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.toolTip(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toolTip(forSegment:)"))]
    pub fn tool_tip(&self, segment: isize) -> Option<String> {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.setTag(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTag(_:forSegment:)"))]
    pub fn set_tag(&self, tag: isize, segment: isize) {
        let _ = (tag, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.tag(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tag(forSegment:)"))]
    pub fn tag(&self, segment: isize) -> isize {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.segmentStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "segmentStyle"))]
    pub fn segment_style(&self) -> NsSegmentedControlStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSSegmentedCell.segmentStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "segmentStyle", set))]
    pub fn set_segment_style(&self, value: NsSegmentedControlStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.drawSegment(_:inFrame:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawSegment(_:inFrame:with:)")
    )]
    pub fn draw_segment(&self, segment: isize, frame: CgRect, control_view: &NsView) {
        let _ = (segment, frame, control_view);
        match self.absent {}
    }
}

impl NsSegmentedCell {
    /// `AppKit.NSSegmentedCell.interiorBackgroundStyle(forSegment:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "interiorBackgroundStyle(forSegment:)")
    )]
    pub fn interior_background_style(&self, segment: isize) -> NsViewBackgroundStyle {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSegmentedCell {
        main.never()
    }

    /// `AppKit.NSSegmentedCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsSegmentedCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSSegmentedCell.init(imageCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(imageCell:)"))]
    pub fn with_image_cell(main: MainThread, image: Option<&NsImage>) -> NsSegmentedCell {
        let _ = image;
        main.never()
    }

    /// `AppKit.NSSegmentedCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsSegmentedCell {
        let _ = coder;
        main.never()
    }
}

/// `AppKit.NSSegmentedControl`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSegmentedControl", main_actor)
)]
pub struct NsSegmentedControl {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSegmentedControl {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSegmentedControl {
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

    /// The value, where `object` is a `AppKit.NSSegmentedControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSegmentedControl> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSegmentedControl) -> bool {
        let _ = other;
        match self.absent {}
    }
}
