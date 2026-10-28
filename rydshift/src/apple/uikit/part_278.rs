// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSearchBar {
    /// `UIKit.UISearchBar.textContentType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContentType"))]
    pub fn text_content_type(&self) -> Option<UiTextContentType> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.textContentType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContentType", set))]
    pub fn set_text_content_type(&self, value: Option<&UiTextContentType>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.passwordRules`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "passwordRules"))]
    pub fn password_rules(&self) -> Option<UiTextInputPasswordRules> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.passwordRules`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "passwordRules", set))]
    pub fn set_password_rules(&self, value: Option<&UiTextInputPasswordRules>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.writingToolsBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "writingToolsBehavior"))]
    pub fn writing_tools_behavior(&self) -> UiWritingToolsBehavior {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.writingToolsBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "writingToolsBehavior", set))]
    pub fn set_writing_tools_behavior(&self, value: UiWritingToolsBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.allowedWritingToolsResultOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedWritingToolsResultOptions")
    )]
    pub fn allowed_writing_tools_result_options(&self) -> UiWritingToolsResultOptions {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.allowedWritingToolsResultOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedWritingToolsResultOptions", set)
    )]
    pub fn set_allowed_writing_tools_result_options(&self, value: &UiWritingToolsResultOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.allowsNumberPadPopover`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "allowsNumberPadPopover",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn allows_number_pad_popover(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.allowsNumberPadPopover`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "allowsNumberPadPopover",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_allows_number_pad_popover(&self, since: SinceIos26_0Catalyst26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }
}

/// `UIKit.UISearchBar.Icon`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UISearchBar.Icon"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiSearchBarIcon {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "search"))]
    Search,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "clear"))]
    Clear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bookmark"))]
    Bookmark,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "resultsList"))]
    ResultsList,
}

/// `UIKit.UISearchBar.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UISearchBar.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiSearchBarStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "prominent"))]
    Prominent,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "minimal"))]
    Minimal,
}

/// `UIKit.UISearchContainerViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UISearchContainerViewController", main_actor)
)]
pub struct UiSearchContainerViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiSearchContainerViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiSearchContainerViewController {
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

    /// The value, where `object` is a `UIKit.UISearchContainerViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiSearchContainerViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiSearchContainerViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiSearchContainerViewController {
    /// `UIKit.UISearchContainerViewController.searchController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchController"))]
    pub fn search_controller(&self) -> UiSearchController {
        match self.absent {}
    }

    /// `UIKit.UISearchContainerViewController.init(searchController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(searchController:)"))]
    pub fn with_search_controller(
        main: MainThread,
        search_controller: &UiSearchController,
    ) -> UiSearchContainerViewController {
        let _ = search_controller;
        main.never()
    }

    /// `UIKit.UISearchContainerViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiSearchContainerViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UISearchContainerViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<UiSearchContainerViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISearchContainerViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSearchContainerViewController {
        main.never()
    }
}
