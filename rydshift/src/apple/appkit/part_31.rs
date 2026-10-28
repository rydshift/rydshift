// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAlert {
    /// `AppKit.NSAlert.showsHelp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsHelp"))]
    pub fn shows_help(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.showsHelp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsHelp", set))]
    pub fn set_shows_help(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAlert.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView"))]
    pub fn accessory_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView", set))]
    pub fn set_accessory_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAlert.layout()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layout()"))]
    pub fn layout(&self) {
        match self.absent {}
    }

    /// `AppKit.NSAlert.runModal()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "runModal()"))]
    pub fn run_modal(&self) -> NsApplicationModalResponse {
        match self.absent {}
    }

    /// `AppKit.NSAlert.showsSuppressionButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsSuppressionButton"))]
    pub fn shows_suppression_button(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSAlert.showsSuppressionButton`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsSuppressionButton", set)
    )]
    pub fn set_shows_suppression_button(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAlert.suppressionButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "suppressionButton"))]
    pub fn suppression_button(&self) -> Option<NsButton> {
        match self.absent {}
    }

    /// `AppKit.NSAlert.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "window"))]
    pub fn window(&self) -> NsWindow {
        match self.absent {}
    }
}

impl NsAlert {
    /// `AppKit.NSAlert.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsAlert {
        main.never()
    }
}

/// `AppKit.NSAlert.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSAlert.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsAlertStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "warning"))]
    Warning,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "informational"))]
    Informational,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "critical"))]
    Critical,
}

/// `AppKit.NSAlignmentFeedbackFilter`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSAlignmentFeedbackFilter")
)]
pub struct NsAlignmentFeedbackFilter {
    pub(crate) absent: Absent,
}

impl Clone for NsAlignmentFeedbackFilter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAlignmentFeedbackFilter {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSAlignmentFeedbackFilter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAlignmentFeedbackFilter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAlignmentFeedbackFilter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAlignmentFeedbackFilter {
    /// `AppKit.NSAlignmentFeedbackFilter.inputEventMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inputEventMask"))]
    pub fn input_event_mask(platform: Platform) -> NsEventEventTypeMask {
        platform.never()
    }

    /// `AppKit.NSAlignmentFeedbackFilter.update(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update(with:)"))]
    pub fn update_with(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSAlignmentFeedbackFilter.update(withPanRecognizer:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update(withPanRecognizer:)"))]
    pub fn update_with_pan_recognizer(&self, pan_recognizer: &NsPanGestureRecognizer) {
        let _ = pan_recognizer;
        match self.absent {}
    }

    /// `AppKit.NSAlignmentFeedbackFilter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsAlignmentFeedbackFilter {
        platform.never()
    }
}

/// `AppKit.NSAnimation`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSAnimation"))]
pub struct NsAnimation {
    pub(crate) absent: Absent,
}

impl Clone for NsAnimation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAnimation {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSAnimation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAnimation> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAnimation) -> bool {
        let _ = other;
        match self.absent {}
    }
}
