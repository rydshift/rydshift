// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsViewFullScreenModeOptionKey {
    /// `AppKit.NSView.FullScreenModeOptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsViewFullScreenModeOptionKey {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSView.FullScreenModeOptionKey.fullScreenModeAllScreens`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullScreenModeAllScreens", main_actor)
    )]
    pub fn full_screen_mode_all_screens(main: MainThread) -> NsViewFullScreenModeOptionKey {
        main.never()
    }

    /// `AppKit.NSView.FullScreenModeOptionKey.fullScreenModeSetting`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullScreenModeSetting", main_actor)
    )]
    pub fn full_screen_mode_setting(main: MainThread) -> NsViewFullScreenModeOptionKey {
        main.never()
    }

    /// `AppKit.NSView.FullScreenModeOptionKey.fullScreenModeWindowLevel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullScreenModeWindowLevel", main_actor)
    )]
    pub fn full_screen_mode_window_level(main: MainThread) -> NsViewFullScreenModeOptionKey {
        main.never()
    }

    /// `AppKit.NSView.FullScreenModeOptionKey.fullScreenModeApplicationPresentationOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "fullScreenModeApplicationPresentationOptions",
            main_actor
        )
    )]
    pub fn full_screen_mode_application_presentation_options(
        main: MainThread,
    ) -> NsViewFullScreenModeOptionKey {
        main.never()
    }
}

/// `any AppKit.NSViewInvalidating`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSViewInvalidating"))]
pub struct AnyNsViewInvalidating {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsViewInvalidating {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsViewInvalidating {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsViewInvalidating) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSView.Invalidations.Constraints`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSView.Invalidations.Constraints")
)]
pub struct NsViewInvalidationsConstraints {
    pub(crate) absent: Absent,
}

impl Clone for NsViewInvalidationsConstraints {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewInvalidationsConstraints {
    /// `AppKit.NSView.Invalidations.Constraints.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> NsViewInvalidationsConstraints {
        main.never()
    }

    /// `AppKit.NSView.Invalidations.Constraints.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &NsView) {
        let _ = view;
        main.never()
    }
}

/// `AppKit.NSView.Invalidations.Display`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSView.Invalidations.Display")
)]
pub struct NsViewInvalidationsDisplay {
    pub(crate) absent: Absent,
}

impl Clone for NsViewInvalidationsDisplay {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewInvalidationsDisplay {
    /// `AppKit.NSView.Invalidations.Display.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> NsViewInvalidationsDisplay {
        main.never()
    }

    /// `AppKit.NSView.Invalidations.Display.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &NsView) {
        let _ = view;
        main.never()
    }
}

/// `AppKit.NSView.Invalidations.IntrinsicContentSize`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSView.Invalidations.IntrinsicContentSize")
)]
pub struct NsViewInvalidationsIntrinsicContentSize {
    pub(crate) absent: Absent,
}

impl Clone for NsViewInvalidationsIntrinsicContentSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewInvalidationsIntrinsicContentSize {
    /// `AppKit.NSView.Invalidations.IntrinsicContentSize.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> NsViewInvalidationsIntrinsicContentSize {
        main.never()
    }

    /// `AppKit.NSView.Invalidations.IntrinsicContentSize.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &NsView) {
        let _ = view;
        main.never()
    }
}

/// `AppKit.NSView.Invalidations.Layout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSView.Invalidations.Layout")
)]
pub struct NsViewInvalidationsLayout {
    pub(crate) absent: Absent,
}

impl Clone for NsViewInvalidationsLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewInvalidationsLayout {
    /// `AppKit.NSView.Invalidations.Layout.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> NsViewInvalidationsLayout {
        main.never()
    }

    /// `AppKit.NSView.Invalidations.Layout.invalidate(view:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "invalidate(view:)", main_actor)
    )]
    pub fn invalidate(&self, main: MainThread, view: &NsView) {
        let _ = view;
        main.never()
    }
}

/// `AppKit.NSView.Invalidations.RestorableState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSView.Invalidations.RestorableState")
)]
pub struct NsViewInvalidationsRestorableState {
    pub(crate) absent: Absent,
}

impl Clone for NsViewInvalidationsRestorableState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
