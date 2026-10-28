// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISearchTab`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISearchTab", main_actor)
)]
pub struct UiSearchTab {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSearchTab {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSearchTab {
    /// The value as a `UIKit.UITab`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_tab(&self) -> UiTab {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISearchTab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSearchTab> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSearchTab) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSearchTab {
    /// `UIKit.UISearchTab.automaticallyActivatesSearch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "automaticallyActivatesSearch",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn automatically_activates_search(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UISearchTab.automaticallyActivatesSearch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "automaticallyActivatesSearch",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_automatically_activates_search(&self, since: SinceIos26_0Catalyst26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UISearchTab.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSearchTab {
        main.never()
    }
}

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
