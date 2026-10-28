// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsProgressIndicator {
    /// Sets `AppKit.NSProgressIndicator.observedProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "observedProgress", set))]
    pub fn set_observed_progress(&self, value: Option<&Progress>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.usesThreadedAnimation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesThreadedAnimation"))]
    pub fn uses_threaded_animation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSProgressIndicator.usesThreadedAnimation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesThreadedAnimation", set)
    )]
    pub fn set_uses_threaded_animation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.startAnimation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startAnimation(_:)"))]
    pub fn start_animation(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.stopAnimation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stopAnimation(_:)"))]
    pub fn stop_animation(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> NsProgressIndicatorStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSProgressIndicator.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&self, value: NsProgressIndicatorStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.sizeToFit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeToFit()"))]
    pub fn size_to_fit(&self) {
        match self.absent {}
    }

    /// `AppKit.NSProgressIndicator.isDisplayedWhenStopped`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDisplayedWhenStopped"))]
    pub fn is_displayed_when_stopped(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSProgressIndicator.isDisplayedWhenStopped`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isDisplayedWhenStopped", set)
    )]
    pub fn set_is_displayed_when_stopped(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsProgressIndicator {
    /// `AppKit.NSProgressIndicator.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsProgressIndicator {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSProgressIndicator.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsProgressIndicator> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSProgressIndicator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsProgressIndicator {
        main.never()
    }

    /// `AppKit.NSProgressIndicator.accessibilityValue()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityValue()"))]
    pub fn accessibility_value(&self) -> Option<NsNumber> {
        match self.absent {}
    }
}

/// `AppKit.NSProgressIndicator.Style`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSProgressIndicator.Style")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsProgressIndicatorStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bar"))]
    Bar,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "spinning"))]
    Spinning,
}

/// `AppKit.NSRectAlignment`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSRectAlignment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsRectAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topLeading"))]
    TopLeading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leading"))]
    Leading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottomLeading"))]
    BottomLeading,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottomTrailing"))]
    BottomTrailing,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "trailing"))]
    Trailing,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topTrailing"))]
    TopTrailing,
}

/// `AppKit.NSResponder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSResponder", main_actor)
)]
pub struct NsResponder {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsResponder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsResponder {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsResponder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsResponder) -> bool {
        let _ = other;
        match self.absent {}
    }
}
