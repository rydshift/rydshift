// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTextInsertionIndicator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTextInsertionIndicator", main_actor)
)]
pub struct NsTextInsertionIndicator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTextInsertionIndicator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTextInsertionIndicator {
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

    /// The value, where `object` is a `AppKit.NSTextInsertionIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextInsertionIndicator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextInsertionIndicator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextInsertionIndicator {
    /// `AppKit.NSTextInsertionIndicator.displayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayMode"))]
    pub fn display_mode(&self) -> NsTextInsertionIndicatorDisplayMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextInsertionIndicator.displayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayMode", set))]
    pub fn set_display_mode(&self, value: NsTextInsertionIndicatorDisplayMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextInsertionIndicator.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextInsertionIndicator.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextInsertionIndicator.automaticModeOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "automaticModeOptions"))]
    pub fn automatic_mode_options(&self) -> NsTextInsertionIndicatorAutomaticModeOptions {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextInsertionIndicator.automaticModeOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "automaticModeOptions", set))]
    pub fn set_automatic_mode_options(&self, value: &NsTextInsertionIndicatorAutomaticModeOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextInsertionIndicator.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsTextInsertionIndicator {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSTextInsertionIndicator.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTextInsertionIndicator> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTextInsertionIndicator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTextInsertionIndicator {
        main.never()
    }
}

/// `AppKit.NSTextInsertionIndicator.AutomaticModeOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTextInsertionIndicator.AutomaticModeOptions")
)]
pub struct NsTextInsertionIndicatorAutomaticModeOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsTextInsertionIndicatorAutomaticModeOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextInsertionIndicatorAutomaticModeOptions {
    /// `AppKit.NSTextInsertionIndicator.AutomaticModeOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(
        main: MainThread,
        raw_value: isize,
    ) -> NsTextInsertionIndicatorAutomaticModeOptions {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSTextInsertionIndicator.AutomaticModeOptions.showEffectsView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showEffectsView", main_actor)
    )]
    pub fn show_effects_view(main: MainThread) -> NsTextInsertionIndicatorAutomaticModeOptions {
        main.never()
    }

    /// `AppKit.NSTextInsertionIndicator.AutomaticModeOptions.showWhileTracking`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showWhileTracking", main_actor)
    )]
    pub fn show_while_tracking(main: MainThread) -> NsTextInsertionIndicatorAutomaticModeOptions {
        main.never()
    }
}

/// `AppKit.NSTextInsertionIndicator.DisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTextInsertionIndicator.DisplayMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTextInsertionIndicatorDisplayMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hidden"))]
    Hidden,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "visible"))]
    Visible,
}

/// `AppKit.NSTextLayoutFragment`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextLayoutFragment"))]
pub struct NsTextLayoutFragment {
    pub(crate) absent: Absent,
}

impl Clone for NsTextLayoutFragment {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextLayoutFragment {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextLayoutFragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextLayoutFragment> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextLayoutFragment) -> bool {
        let _ = other;
        match self.absent {}
    }
}
