// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSViewController.TransitionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSViewController.TransitionOptions")
)]
pub struct NsViewControllerTransitionOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsViewControllerTransitionOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewControllerTransitionOptions {
    /// `AppKit.NSViewController.TransitionOptions.crossfade`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "crossfade", main_actor)
    )]
    pub fn crossfade(main: MainThread) -> NsViewControllerTransitionOptions {
        main.never()
    }

    /// `AppKit.NSViewController.TransitionOptions.slideUp`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "slideUp", main_actor)
    )]
    pub fn slide_up(main: MainThread) -> NsViewControllerTransitionOptions {
        main.never()
    }

    /// `AppKit.NSViewController.TransitionOptions.slideDown`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "slideDown", main_actor)
    )]
    pub fn slide_down(main: MainThread) -> NsViewControllerTransitionOptions {
        main.never()
    }

    /// `AppKit.NSViewController.TransitionOptions.slideLeft`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "slideLeft", main_actor)
    )]
    pub fn slide_left(main: MainThread) -> NsViewControllerTransitionOptions {
        main.never()
    }

    /// `AppKit.NSViewController.TransitionOptions.slideRight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "slideRight", main_actor)
    )]
    pub fn slide_right(main: MainThread) -> NsViewControllerTransitionOptions {
        main.never()
    }

    /// `AppKit.NSViewController.TransitionOptions.slideForward`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "slideForward", main_actor)
    )]
    pub fn slide_forward(main: MainThread) -> NsViewControllerTransitionOptions {
        main.never()
    }

    /// `AppKit.NSViewController.TransitionOptions.slideBackward`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "slideBackward", main_actor)
    )]
    pub fn slide_backward(main: MainThread) -> NsViewControllerTransitionOptions {
        main.never()
    }

    /// `AppKit.NSViewController.TransitionOptions.allowUserInteraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowUserInteraction", main_actor)
    )]
    pub fn allow_user_interaction(main: MainThread) -> NsViewControllerTransitionOptions {
        main.never()
    }
}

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
