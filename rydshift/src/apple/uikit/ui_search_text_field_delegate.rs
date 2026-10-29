// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UISearchTextFieldDelegate`, which a type conforms to through an adapter: `AnyUiSearchTextFieldDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UISearchTextFieldDelegate")
)]
pub trait UiSearchTextFieldDelegate: Sized + 'static {
    /// `UIKit.UISearchTextFieldDelegate.searchTextField(_:didSelect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchTextField(_:didSelect:)")
    )]
    fn search_text_field_did_select(
        &self,
        main: MainThread,
        search_text_field: UiSearchTextField,
        suggestion: AnyUiSearchSuggestion,
    ) {
        let _ = (search_text_field, suggestion);
        main.never()
    }

    /// `UIKit.UISearchTextFieldDelegate.searchTextField(_:itemProviderForCopying:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "searchTextField(_:itemProviderForCopying:)")
    )]
    fn search_text_field_item_provider_for_copying(
        &self,
        main: MainThread,
        search_text_field: UiSearchTextField,
        token: UiSearchToken,
    ) -> NsItemProvider {
        let _ = (search_text_field, token);
        main.never()
    }

    /// `UIKit.UISearchTextFieldDelegate.textFieldDidBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldDidBeginEditing(_:)")
    )]
    fn text_field_did_begin_editing(&self, main: MainThread, text_field: UiTextField) {
        let _ = text_field;
        main.never()
    }

    /// `UIKit.UISearchTextFieldDelegate.textFieldDidChangeSelection(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldDidChangeSelection(_:)")
    )]
    fn text_field_did_change_selection(&self, main: MainThread, text_field: UiTextField) {
        let _ = text_field;
        main.never()
    }

    /// `UIKit.UISearchTextFieldDelegate.textFieldDidEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldDidEndEditing(_:)")
    )]
    fn text_field_did_end_editing(&self, main: MainThread, text_field: UiTextField) {
        let _ = text_field;
        main.never()
    }

    /// `UIKit.UISearchTextFieldDelegate.textFieldDidEndEditing(_:reason:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldDidEndEditing(_:reason:)")
    )]
    fn text_field_did_end_editing_reason(
        &self,
        main: MainThread,
        text_field: UiTextField,
        reason: UiTextFieldDidEndEditingReason,
    ) {
        let _ = (text_field, reason);
        main.never()
    }

    /// `UIKit.UISearchTextFieldDelegate.textFieldShouldBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldShouldBeginEditing(_:)")
    )]
    fn text_field_should_begin_editing(&self, main: MainThread, text_field: UiTextField) -> bool {
        let _ = text_field;
        main.never()
    }

    /// `UIKit.UISearchTextFieldDelegate.textFieldShouldClear(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldShouldClear(_:)")
    )]
    fn text_field_should_clear(&self, main: MainThread, text_field: UiTextField) -> bool {
        let _ = text_field;
        main.never()
    }

    /// `UIKit.UISearchTextFieldDelegate.textFieldShouldEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldShouldEndEditing(_:)")
    )]
    fn text_field_should_end_editing(&self, main: MainThread, text_field: UiTextField) -> bool {
        let _ = text_field;
        main.never()
    }

    /// `UIKit.UISearchTextFieldDelegate.textFieldShouldReturn(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldShouldReturn(_:)")
    )]
    fn text_field_should_return(&self, main: MainThread, text_field: UiTextField) -> bool {
        let _ = text_field;
        main.never()
    }

    /// `UIKit.UISearchTextFieldDelegate.textField(_:willDismissEditMenuWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textField(_:willDismissEditMenuWith:)")
    )]
    fn text_field_will_dismiss_edit_menu_with(
        &self,
        main: MainThread,
        text_field: UiTextField,
        animator: AnyUiEditMenuInteractionAnimating,
    ) {
        let _ = (text_field, animator);
        main.never()
    }

    /// `UIKit.UISearchTextFieldDelegate.textField(_:willPresentEditMenuWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textField(_:willPresentEditMenuWith:)")
    )]
    fn text_field_will_present_edit_menu_with(
        &self,
        main: MainThread,
        text_field: UiTextField,
        animator: AnyUiEditMenuInteractionAnimating,
    ) {
        let _ = (text_field, animator);
        main.never()
    }
}

/// `any UIKit.UISearchTextFieldPasteItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UISearchTextFieldPasteItem", main_actor)
)]
pub struct AnyUiSearchTextFieldPasteItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiSearchTextFieldPasteItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiSearchTextFieldPasteItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiSearchTextFieldPasteItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UISearchToken`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISearchToken", main_actor)
)]
pub struct UiSearchToken {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSearchToken {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSearchToken {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UISearchToken`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSearchToken> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSearchToken) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSearchToken {
    /// `UIKit.UISearchToken.init(icon:text:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(icon:text:)"))]
    pub fn with_icon_text(main: MainThread, icon: Option<&UiImage>, text: &str) -> UiSearchToken {
        let _ = (icon, text);
        main.never()
    }

    /// `UIKit.UISearchToken.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSearchToken {
        main.never()
    }
}
