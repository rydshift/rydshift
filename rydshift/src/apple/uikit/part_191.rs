// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiInputViewController {
    /// `UIKit.UIInputViewController.inputView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputView"))]
    pub fn input_view(&self) -> Option<UiInputView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIInputViewController.inputView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputView", set))]
    pub fn set_input_view(&self, value: Option<&UiInputView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIInputViewController.primaryLanguage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryLanguage"))]
    pub fn primary_language(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIInputViewController.primaryLanguage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryLanguage", set))]
    pub fn set_primary_language(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIInputViewController.hasDictationKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasDictationKey"))]
    pub fn has_dictation_key(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIInputViewController.hasDictationKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasDictationKey", set))]
    pub fn set_has_dictation_key(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIInputViewController.hasFullAccess`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasFullAccess"))]
    pub fn has_full_access(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIInputViewController.needsInputModeSwitchKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "needsInputModeSwitchKey"))]
    pub fn needs_input_mode_switch_key(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIInputViewController.dismissKeyboard()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissKeyboard()"))]
    pub fn dismiss_keyboard(&self) {
        match self.absent {}
    }

    /// `UIKit.UIInputViewController.advanceToNextInputMode()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "advanceToNextInputMode()"))]
    pub fn advance_to_next_input_mode(&self) {
        match self.absent {}
    }
}

impl UiInputViewController {
    /// `UIKit.UIInputViewController.handleInputModeList(from:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "handleInputModeList(from:with:)")
    )]
    pub fn handle_input_mode_list(&self, view: &UiView, event: &UiEvent) {
        let _ = (view, event);
        match self.absent {}
    }

    /// `UIKit.UIInputViewController.requestSupplementaryLexicon(completion:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "requestSupplementaryLexicon(completion:)",
            callback = "main"
        )
    )]
    pub fn request_supplementary_lexicon(&self, completion_handler: Box<dyn FnMut(UiLexicon)>) {
        let _ = completion_handler;
        match self.absent {}
    }

    /// `UIKit.UIInputViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiInputViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UIInputViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiInputViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIInputViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiInputViewController {
        main.never()
    }
}

/// `UIKit.UIInputView.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIInputView.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiInputViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "keyboard"))]
    Keyboard,
}

/// `UIKit.UIInterfaceOrientation`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIInterfaceOrientation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiInterfaceOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "portrait"))]
    Portrait,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "portraitUpsideDown"))]
    PortraitUpsideDown,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "landscapeLeft"))]
    LandscapeLeft,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "landscapeRight"))]
    LandscapeRight,
}

/// `UIKit.UIInterfaceOrientationMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIInterfaceOrientationMask")
)]
pub struct UiInterfaceOrientationMask {
    pub(crate) absent: Absent,
}

impl Clone for UiInterfaceOrientationMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiInterfaceOrientationMask {
    /// `UIKit.UIInterfaceOrientationMask.portrait`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "portrait"))]
    pub fn portrait(platform: Platform) -> UiInterfaceOrientationMask {
        platform.never()
    }

    /// `UIKit.UIInterfaceOrientationMask.landscapeLeft`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "landscapeLeft"))]
    pub fn landscape_left(platform: Platform) -> UiInterfaceOrientationMask {
        platform.never()
    }

    /// `UIKit.UIInterfaceOrientationMask.landscapeRight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "landscapeRight"))]
    pub fn landscape_right(platform: Platform) -> UiInterfaceOrientationMask {
        platform.never()
    }

    /// `UIKit.UIInterfaceOrientationMask.portraitUpsideDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "portraitUpsideDown"))]
    pub fn portrait_upside_down(platform: Platform) -> UiInterfaceOrientationMask {
        platform.never()
    }

    /// `UIKit.UIInterfaceOrientationMask.landscape`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "landscape"))]
    pub fn landscape(platform: Platform) -> UiInterfaceOrientationMask {
        platform.never()
    }

    /// `UIKit.UIInterfaceOrientationMask.all`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "all"))]
    pub fn all(platform: Platform) -> UiInterfaceOrientationMask {
        platform.never()
    }

    /// `UIKit.UIInterfaceOrientationMask.allButUpsideDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "allButUpsideDown"))]
    pub fn all_but_upside_down(platform: Platform) -> UiInterfaceOrientationMask {
        platform.never()
    }
}
