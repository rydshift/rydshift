// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiInputViewController {
    /// `UIKit.UIInputViewController.advanceToNextInputMode()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "advanceToNextInputMode()"))]
    pub fn advance_to_next_input_mode(&self) {
        match self.absent {}
    }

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

    /// `UIKit.UIInputViewController.selectionWillChange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectionWillChange(_:)"))]
    pub fn selection_will_change(&self, text_input: Option<&AnyUiTextInput>) {
        let _ = text_input;
        match self.absent {}
    }

    /// `UIKit.UIInputViewController.selectionDidChange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectionDidChange(_:)"))]
    pub fn selection_did_change(&self, text_input: Option<&AnyUiTextInput>) {
        let _ = text_input;
        match self.absent {}
    }

    /// `UIKit.UIInputViewController.textWillChange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textWillChange(_:)"))]
    pub fn text_will_change(&self, text_input: Option<&AnyUiTextInput>) {
        let _ = text_input;
        match self.absent {}
    }

    /// `UIKit.UIInputViewController.textDidChange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textDidChange(_:)"))]
    pub fn text_did_change(&self, text_input: Option<&AnyUiTextInput>) {
        let _ = text_input;
        match self.absent {}
    }
}

/// `UIKit.UIInputView.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIInputView.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiInputViewStyle(pub isize);

impl UiInputViewStyle {
    /// `UIKit.UIInputView.Style.default`.
    pub const DEFAULT: UiInputViewStyle = UiInputViewStyle(0);

    /// `UIKit.UIInputView.Style.keyboard`.
    pub const KEYBOARD: UiInputViewStyle = UiInputViewStyle(1);
}

/// `any UIKit.UIInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIInteraction", main_actor)
)]
pub struct AnyUiInteraction {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiInteraction {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiInteraction) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIInterfaceOrientation`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIInterfaceOrientation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiInterfaceOrientation(pub isize);

impl UiInterfaceOrientation {
    /// `UIKit.UIInterfaceOrientation.unknown`.
    pub const UNKNOWN: UiInterfaceOrientation = UiInterfaceOrientation(0);

    /// `UIKit.UIInterfaceOrientation.portrait`.
    pub const PORTRAIT: UiInterfaceOrientation = UiInterfaceOrientation(1);

    /// `UIKit.UIInterfaceOrientation.portraitUpsideDown`.
    pub const PORTRAIT_UPSIDE_DOWN: UiInterfaceOrientation = UiInterfaceOrientation(2);

    /// `UIKit.UIInterfaceOrientation.landscapeLeft`.
    pub const LANDSCAPE_LEFT: UiInterfaceOrientation = UiInterfaceOrientation(4);

    /// `UIKit.UIInterfaceOrientation.landscapeRight`.
    pub const LANDSCAPE_RIGHT: UiInterfaceOrientation = UiInterfaceOrientation(3);
}

/// `UIKit.UIInterfaceOrientationMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIInterfaceOrientationMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiInterfaceOrientationMask(pub usize);

impl std::ops::BitOr for UiInterfaceOrientationMask {
    type Output = UiInterfaceOrientationMask;

    fn bitor(self, other: UiInterfaceOrientationMask) -> UiInterfaceOrientationMask {
        UiInterfaceOrientationMask(self.0 | other.0)
    }
}

impl UiInterfaceOrientationMask {
    /// `UIKit.UIInterfaceOrientationMask.portrait`.
    pub const PORTRAIT: UiInterfaceOrientationMask = UiInterfaceOrientationMask(2);

    /// `UIKit.UIInterfaceOrientationMask.landscapeLeft`.
    pub const LANDSCAPE_LEFT: UiInterfaceOrientationMask = UiInterfaceOrientationMask(16);

    /// `UIKit.UIInterfaceOrientationMask.landscapeRight`.
    pub const LANDSCAPE_RIGHT: UiInterfaceOrientationMask = UiInterfaceOrientationMask(8);

    /// `UIKit.UIInterfaceOrientationMask.portraitUpsideDown`.
    pub const PORTRAIT_UPSIDE_DOWN: UiInterfaceOrientationMask = UiInterfaceOrientationMask(4);

    /// `UIKit.UIInterfaceOrientationMask.landscape`.
    pub const LANDSCAPE: UiInterfaceOrientationMask = UiInterfaceOrientationMask(24);

    /// `UIKit.UIInterfaceOrientationMask.all`.
    pub const ALL: UiInterfaceOrientationMask = UiInterfaceOrientationMask(30);

    /// `UIKit.UIInterfaceOrientationMask.allButUpsideDown`.
    pub const ALL_BUT_UPSIDE_DOWN: UiInterfaceOrientationMask = UiInterfaceOrientationMask(26);
}
