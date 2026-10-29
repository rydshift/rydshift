// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSViewControllerPresentationAnimator`, which a type conforms to through an adapter: `AnyNsViewControllerPresentationAnimator::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSViewControllerPresentationAnimator")
)]
pub trait NsViewControllerPresentationAnimator: Sized + 'static {
    /// `AppKit.NSViewControllerPresentationAnimator.animateDismissal(of:from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "animateDismissal(of:from:)")
    )]
    fn animate_dismissal(
        &self,
        main: MainThread,
        view_controller: NsViewController,
        from_view_controller: NsViewController,
    );

    /// `AppKit.NSViewControllerPresentationAnimator.animatePresentation(of:from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "animatePresentation(of:from:)")
    )]
    fn animate_presentation(
        &self,
        main: MainThread,
        view_controller: NsViewController,
        from_view_controller: NsViewController,
    );
}

/// `AppKit.NSViewController.TransitionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSViewController.TransitionOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsViewControllerTransitionOptions(pub usize);

impl std::ops::BitOr for NsViewControllerTransitionOptions {
    type Output = NsViewControllerTransitionOptions;

    fn bitor(self, other: NsViewControllerTransitionOptions) -> NsViewControllerTransitionOptions {
        NsViewControllerTransitionOptions(self.0 | other.0)
    }
}

impl NsViewControllerTransitionOptions {
    /// `AppKit.NSViewController.TransitionOptions.crossfade`.
    pub const CROSSFADE: NsViewControllerTransitionOptions = NsViewControllerTransitionOptions(1);

    /// `AppKit.NSViewController.TransitionOptions.slideUp`.
    pub const SLIDE_UP: NsViewControllerTransitionOptions = NsViewControllerTransitionOptions(16);

    /// `AppKit.NSViewController.TransitionOptions.slideDown`.
    pub const SLIDE_DOWN: NsViewControllerTransitionOptions = NsViewControllerTransitionOptions(32);

    /// `AppKit.NSViewController.TransitionOptions.slideLeft`.
    pub const SLIDE_LEFT: NsViewControllerTransitionOptions = NsViewControllerTransitionOptions(64);

    /// `AppKit.NSViewController.TransitionOptions.slideRight`.
    pub const SLIDE_RIGHT: NsViewControllerTransitionOptions =
        NsViewControllerTransitionOptions(128);

    /// `AppKit.NSViewController.TransitionOptions.slideForward`.
    pub const SLIDE_FORWARD: NsViewControllerTransitionOptions =
        NsViewControllerTransitionOptions(320);

    /// `AppKit.NSViewController.TransitionOptions.slideBackward`.
    pub const SLIDE_BACKWARD: NsViewControllerTransitionOptions =
        NsViewControllerTransitionOptions(384);

    /// `AppKit.NSViewController.TransitionOptions.allowUserInteraction`.
    pub const ALLOW_USER_INTERACTION: NsViewControllerTransitionOptions =
        NsViewControllerTransitionOptions(4096);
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
