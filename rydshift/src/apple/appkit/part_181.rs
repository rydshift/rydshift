// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFormCell {
    /// `AppKit.NSFormCell.placeholderString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderString"))]
    pub fn placeholder_string(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSFormCell.placeholderString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderString", set))]
    pub fn set_placeholder_string(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSFormCell.placeholderAttributedString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedString")
    )]
    pub fn placeholder_attributed_string(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `AppKit.NSFormCell.placeholderAttributedString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedString", set)
    )]
    pub fn set_placeholder_attributed_string(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSFormCell.titleAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleAlignment"))]
    pub fn title_alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// Sets `AppKit.NSFormCell.titleAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleAlignment", set))]
    pub fn set_title_alignment(&self, value: NsTextAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSFormCell.titleBaseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleBaseWritingDirection"))]
    pub fn title_base_writing_direction(&self) -> NsWritingDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSFormCell.titleBaseWritingDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titleBaseWritingDirection", set)
    )]
    pub fn set_title_base_writing_direction(&self, value: NsWritingDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSFormCell.preferredTextFieldWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredTextFieldWidth"))]
    pub fn preferred_text_field_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSFormCell.preferredTextFieldWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredTextFieldWidth", set)
    )]
    pub fn set_preferred_text_field_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsFormCell {
    /// `AppKit.NSFormCell.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle"))]
    pub fn attributed_title(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `AppKit.NSFormCell.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle", set))]
    pub fn set_attributed_title(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSFormCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsFormCell {
        main.never()
    }
}

/// `AppKit.NSGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSGestureRecognizer", main_actor)
)]
pub struct NsGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsGestureRecognizer {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsGestureRecognizer {
    /// `AppKit.NSGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsGestureRecognizer> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSGestureRecognizer.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state"))]
    pub fn state(&self) -> NsGestureRecognizerState {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.state`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "state", set))]
    pub fn set_state(&self, value: NsGestureRecognizerState) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.pressureConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pressureConfiguration"))]
    pub fn pressure_configuration(&self) -> NsPressureConfiguration {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.pressureConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "pressureConfiguration", set)
    )]
    pub fn set_pressure_configuration(&self, value: &NsPressureConfiguration) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGestureRecognizer.delaysPrimaryMouseButtonEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "delaysPrimaryMouseButtonEvents")
    )]
    pub fn delays_primary_mouse_button_events(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSGestureRecognizer.delaysPrimaryMouseButtonEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "delaysPrimaryMouseButtonEvents", set)
    )]
    pub fn set_delays_primary_mouse_button_events(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
