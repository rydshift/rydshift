// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    pub fn set_automatic_mode_options(&self, value: NsTextInsertionIndicatorAutomaticModeOptions) {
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
    rydshift_tool::apple(raw = "AppKit.NSTextInsertionIndicator.AutomaticModeOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextInsertionIndicatorAutomaticModeOptions(pub isize);

impl std::ops::BitOr for NsTextInsertionIndicatorAutomaticModeOptions {
    type Output = NsTextInsertionIndicatorAutomaticModeOptions;

    fn bitor(
        self,
        other: NsTextInsertionIndicatorAutomaticModeOptions,
    ) -> NsTextInsertionIndicatorAutomaticModeOptions {
        NsTextInsertionIndicatorAutomaticModeOptions(self.0 | other.0)
    }
}

impl NsTextInsertionIndicatorAutomaticModeOptions {
    /// `AppKit.NSTextInsertionIndicator.AutomaticModeOptions.showEffectsView`.
    pub const SHOW_EFFECTS_VIEW: NsTextInsertionIndicatorAutomaticModeOptions =
        NsTextInsertionIndicatorAutomaticModeOptions(1);

    /// `AppKit.NSTextInsertionIndicator.AutomaticModeOptions.showWhileTracking`.
    pub const SHOW_WHILE_TRACKING: NsTextInsertionIndicatorAutomaticModeOptions =
        NsTextInsertionIndicatorAutomaticModeOptions(2);
}

/// `AppKit.NSTextInsertionIndicator.DisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTextInsertionIndicator.DisplayMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextInsertionIndicatorDisplayMode(pub isize);

impl NsTextInsertionIndicatorDisplayMode {
    /// `AppKit.NSTextInsertionIndicator.DisplayMode.automatic`.
    pub const AUTOMATIC: NsTextInsertionIndicatorDisplayMode =
        NsTextInsertionIndicatorDisplayMode(0);

    /// `AppKit.NSTextInsertionIndicator.DisplayMode.hidden`.
    pub const HIDDEN: NsTextInsertionIndicatorDisplayMode = NsTextInsertionIndicatorDisplayMode(1);

    /// `AppKit.NSTextInsertionIndicator.DisplayMode.visible`.
    pub const VISIBLE: NsTextInsertionIndicatorDisplayMode = NsTextInsertionIndicatorDisplayMode(2);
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
