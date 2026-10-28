// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsSegmentedControl {
    /// `AppKit.NSSegmentedControl.segmentCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "segmentCount"))]
    pub fn segment_count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSSegmentedControl.segmentCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "segmentCount", set))]
    pub fn set_segment_count(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.selectedSegment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedSegment"))]
    pub fn selected_segment(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSSegmentedControl.selectedSegment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedSegment", set))]
    pub fn set_selected_segment(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.selectSegment(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectSegment(withTag:)"))]
    pub fn select_segment(&self, tag: isize) -> bool {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setWidth(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setWidth(_:forSegment:)"))]
    pub fn set_width(&self, width: f64, segment: isize) {
        let _ = (width, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.width(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "width(forSegment:)"))]
    pub fn width(&self, segment: isize) -> f64 {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setImage(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setImage(_:forSegment:)"))]
    pub fn set_image(&self, image: Option<&NsImage>, segment: isize) {
        let _ = (image, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.image(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "image(forSegment:)"))]
    pub fn image(&self, segment: isize) -> Option<NsImage> {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setImageScaling(_:forSegment:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setImageScaling(_:forSegment:)")
    )]
    pub fn set_image_scaling(&self, scaling: NsImageScaling, segment: isize) {
        let _ = (scaling, segment);
        match self.absent {}
    }
}

impl NsSegmentedControl {
    /// `AppKit.NSSegmentedControl.imageScaling(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "imageScaling(forSegment:)"))]
    pub fn image_scaling(&self, segment: isize) -> NsImageScaling {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setLabel(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setLabel(_:forSegment:)"))]
    pub fn set_label(&self, label: &str, segment: isize) {
        let _ = (label, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.label(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "label(forSegment:)"))]
    pub fn label(&self, segment: isize) -> Option<String> {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setMenu(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setMenu(_:forSegment:)"))]
    pub fn set_menu(&self, menu: Option<&NsMenu>, segment: isize) {
        let _ = (menu, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.menu(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "menu(forSegment:)"))]
    pub fn menu(&self, segment: isize) -> Option<NsMenu> {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setSelected(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelected(_:forSegment:)"))]
    pub fn set_selected(&self, selected: bool, segment: isize) {
        let _ = (selected, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.isSelected(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isSelected(forSegment:)"))]
    pub fn is_selected(&self, segment: isize) -> bool {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setEnabled(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setEnabled(_:forSegment:)"))]
    pub fn set_enabled(&self, enabled: bool, segment: isize) {
        let _ = (enabled, segment);
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.isEnabled(forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isEnabled(forSegment:)"))]
    pub fn is_enabled(&self, segment: isize) -> bool {
        let _ = segment;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedControl.setToolTip(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setToolTip(_:forSegment:)"))]
    pub fn set_tool_tip(&self, tool_tip: Option<&str>, segment: isize) {
        let _ = (tool_tip, segment);
        match self.absent {}
    }
}
