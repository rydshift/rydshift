// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyUiInputViewAudioFeedback {
    /// An object that conforms to `UIKit.UIInputViewAudioFeedback` by `value`'s impl of `UiInputViewAudioFeedback`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiInputViewAudioFeedback>(
        main: MainThread,
        value: T,
    ) -> AnyUiInputViewAudioFeedback {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIInputViewAudioFeedback`, which a type conforms to through an adapter: `AnyUiInputViewAudioFeedback::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIInputViewAudioFeedback")
)]
pub trait UiInputViewAudioFeedback: Sized + 'static {}

/// `UIKit.UIInputViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIInputViewController", main_actor)
)]
pub struct UiInputViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiInputViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiInputViewController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIInputViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiInputViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiInputViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

    /// `UIKit.UIInputViewController.textDocumentProxy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDocumentProxy"))]
    pub fn text_document_proxy(&self) -> AnyUiTextDocumentProxy {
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
}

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
