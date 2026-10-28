// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSSecureTextFieldCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSecureTextFieldCell", main_actor)
)]
pub struct NsSecureTextFieldCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSecureTextFieldCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSecureTextFieldCell {
    /// The value as a `AppKit.NSTextFieldCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_field_cell(&self) -> NsTextFieldCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSSecureTextFieldCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSecureTextFieldCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSecureTextFieldCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSecureTextFieldCell {
    /// `AppKit.NSSecureTextFieldCell.echosBullets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "echosBullets"))]
    pub fn echos_bullets(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSSecureTextFieldCell.echosBullets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "echosBullets", set))]
    pub fn set_echos_bullets(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSecureTextFieldCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsSecureTextFieldCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSSecureTextFieldCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsSecureTextFieldCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSSecureTextFieldCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsSecureTextFieldCell {
        main.never()
    }
}

/// `AppKit.NSSegmentedCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSegmentedCell", main_actor)
)]
pub struct NsSegmentedCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSegmentedCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSegmentedCell {
    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSSegmentedCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSegmentedCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSegmentedCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSegmentedCell {
    /// `AppKit.NSSegmentedCell.segmentCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "segmentCount"))]
    pub fn segment_count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSSegmentedCell.segmentCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "segmentCount", set))]
    pub fn set_segment_count(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.selectedSegment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedSegment"))]
    pub fn selected_segment(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSSegmentedCell.selectedSegment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedSegment", set))]
    pub fn set_selected_segment(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.selectSegment(withTag:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectSegment(withTag:)"))]
    pub fn select_segment(&self, tag: isize) -> bool {
        let _ = tag;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.makeNextSegmentKey()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeNextSegmentKey()"))]
    pub fn make_next_segment_key(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.makePreviousSegmentKey()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makePreviousSegmentKey()"))]
    pub fn make_previous_segment_key(&self) {
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.trackingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trackingMode"))]
    pub fn tracking_mode(&self) -> NsSegmentedControlSwitchTracking {
        match self.absent {}
    }

    /// Sets `AppKit.NSSegmentedCell.trackingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trackingMode", set))]
    pub fn set_tracking_mode(&self, value: NsSegmentedControlSwitchTracking) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSegmentedCell.setWidth(_:forSegment:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setWidth(_:forSegment:)"))]
    pub fn set_width(&self, width: f64, segment: isize) {
        let _ = (width, segment);
        match self.absent {}
    }
}
