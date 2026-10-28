// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISearchTextField`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISearchTextField", main_actor)
)]
pub struct UiSearchTextField {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSearchTextField {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSearchTextField {
    /// The value as a `UIKit.UITextField`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_text_field(&self) -> UiTextField {
        match self.absent {}
    }

    /// The value as a `UIKit.UIControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_control(&self) -> UiControl {
        match self.absent {}
    }

    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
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

    /// The value, where `object` is a `UIKit.UISearchTextField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSearchTextField> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSearchTextField) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSearchTextField {
    /// `UIKit.UISearchTextField.tokens`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokens"))]
    pub fn tokens(&self) -> Vec<UiSearchToken> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchTextField.tokens`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokens", set))]
    pub fn set_tokens(&self, value: &[&UiSearchToken]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchTextField.insertToken(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertToken(_:at:)"))]
    pub fn insert_token(&self, token: &UiSearchToken, token_index: isize) {
        let _ = (token, token_index);
        match self.absent {}
    }

    /// `UIKit.UISearchTextField.removeToken(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeToken(at:)"))]
    pub fn remove_token(&self, token_index: isize) {
        let _ = token_index;
        match self.absent {}
    }

    /// `UIKit.UISearchTextField.positionOfToken(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "positionOfToken(at:)"))]
    pub fn position_of_token(&self, token_index: isize) -> UiTextPosition {
        let _ = token_index;
        match self.absent {}
    }

    /// `UIKit.UISearchTextField.tokens(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tokens(in:)"))]
    pub fn tokens_in(&self, text_range: &UiTextRange) -> Vec<UiSearchToken> {
        let _ = text_range;
        match self.absent {}
    }

    /// `UIKit.UISearchTextField.textualRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textualRange"))]
    pub fn textual_range(&self) -> UiTextRange {
        match self.absent {}
    }

    /// `UIKit.UISearchTextField.replaceTextualPortion(of:with:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replaceTextualPortion(of:with:at:)")
    )]
    pub fn replace_textual_portion(
        &self,
        text_range: &UiTextRange,
        token: &UiSearchToken,
        token_index: isize,
    ) {
        let _ = (text_range, token, token_index);
        match self.absent {}
    }

    /// `UIKit.UISearchTextField.tokenBackgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokenBackgroundColor"))]
    pub fn token_background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchTextField.tokenBackgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokenBackgroundColor", set))]
    pub fn set_token_background_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiSearchTextField {
    /// `UIKit.UISearchTextField.allowsDeletingTokens`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsDeletingTokens"))]
    pub fn allows_deleting_tokens(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchTextField.allowsDeletingTokens`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsDeletingTokens", set))]
    pub fn set_allows_deleting_tokens(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchTextField.allowsCopyingTokens`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCopyingTokens"))]
    pub fn allows_copying_tokens(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchTextField.allowsCopyingTokens`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsCopyingTokens", set))]
    pub fn set_allows_copying_tokens(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchTextField.searchSuggestions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchSuggestions"))]
    pub fn search_suggestions(&self) -> Option<Vec<AnyUiSearchSuggestion>> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchTextField.searchSuggestions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchSuggestions", set))]
    pub fn set_search_suggestions(&self, value: Option<&[&AnyUiSearchSuggestion]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchTextField.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiSearchTextField {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UISearchTextField.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSearchTextField> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISearchTextField.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiSearchTextField {
        let _ = (frame, primary_action);
        main.never()
    }

    /// `UIKit.UISearchTextField.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSearchTextField {
        main.never()
    }
}
