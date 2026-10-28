// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSView.DefinitionOptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSView.DefinitionOptionKey")
)]
pub struct NsViewDefinitionOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsViewDefinitionOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewDefinitionOptionKey {
    /// `AppKit.NSView.DefinitionOptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsViewDefinitionOptionKey {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSView.DefinitionOptionKey.presentationType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "presentationType", main_actor)
    )]
    pub fn presentation_type(main: MainThread) -> NsViewDefinitionOptionKey {
        main.never()
    }
}

/// `AppKit.NSView.DefinitionPresentationType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSView.DefinitionPresentationType")
)]
pub struct NsViewDefinitionPresentationType {
    pub(crate) absent: Absent,
}

impl Clone for NsViewDefinitionPresentationType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewDefinitionPresentationType {
    /// `AppKit.NSView.DefinitionPresentationType.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsViewDefinitionPresentationType {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSView.DefinitionPresentationType.overlay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "overlay", main_actor)
    )]
    pub fn overlay(main: MainThread) -> NsViewDefinitionPresentationType {
        main.never()
    }

    /// `AppKit.NSView.DefinitionPresentationType.dictionaryApplication`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "dictionaryApplication", main_actor)
    )]
    pub fn dictionary_application(main: MainThread) -> NsViewDefinitionPresentationType {
        main.never()
    }
}

/// `AppKit.NSView.FullScreenModeOptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSView.FullScreenModeOptionKey")
)]
pub struct NsViewFullScreenModeOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsViewFullScreenModeOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
