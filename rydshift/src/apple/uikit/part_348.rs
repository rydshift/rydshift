// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `any UIKit.UISearchTextFieldDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISearchTextFieldDelegate", main_actor)
)]
pub struct AnyUiSearchTextFieldDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSearchTextFieldDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSearchTextFieldDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSearchTextFieldDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiSearchTextFieldDelegate {
    /// An object that conforms to `UIKit.UISearchTextFieldDelegate` by `value`'s impl of `UiSearchTextFieldDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiSearchTextFieldDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiSearchTextFieldDelegate {
        let _ = value;
        main.never()
    }
}
