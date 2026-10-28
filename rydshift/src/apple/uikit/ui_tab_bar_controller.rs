// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITabBarController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITabBarController", main_actor)
)]
pub struct UiTabBarController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTabBarController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTabBarController {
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

    /// The value, where `object` is a `UIKit.UITabBarController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTabBarController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTabBarController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTabBarController {
    /// `UIKit.UITabBarController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiTabBarControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiTabBarControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.mode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mode"))]
    pub fn mode(&self) -> UiTabBarControllerMode {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.mode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mode", set))]
    pub fn set_mode(&self, value: UiTabBarControllerMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.sidebar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sidebar"))]
    pub fn sidebar(&self) -> UiTabBarControllerSidebar {
        match self.absent {}
    }

    /// `UIKit.UITabBarController.customizationIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationIdentifier"))]
    pub fn customization_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.customizationIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customizationIdentifier", set)
    )]
    pub fn set_customization_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.compactTabIdentifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "compactTabIdentifiers"))]
    pub fn compact_tab_identifiers(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.compactTabIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "compactTabIdentifiers", set)
    )]
    pub fn set_compact_tab_identifiers(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.selectedTab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedTab"))]
    pub fn selected_tab(&self) -> Option<UiTab> {
        match self.absent {}
    }
}

impl UiTabBarController {
    /// Sets `UIKit.UITabBarController.selectedTab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedTab", set))]
    pub fn set_selected_tab(&self, value: Option<&UiTab>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.tabs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabs"))]
    pub fn tabs(&self) -> Vec<UiTab> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.tabs`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabs", set))]
    pub fn set_tabs(&self, value: &[&UiTab]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.setTabs(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTabs(_:animated:)"))]
    pub fn set_tabs_animated(&self, tabs: &[&UiTab], animated: bool) {
        let _ = (tabs, animated);
        match self.absent {}
    }

    /// `UIKit.UITabBarController.tab(forIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tab(forIdentifier:)"))]
    pub fn tab(&self, identifier: &str) -> Option<UiTab> {
        let _ = identifier;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.init(tabs:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(tabs:)"))]
    pub fn with_tabs(main: MainThread, tabs: &[&UiTab]) -> UiTabBarController {
        let _ = tabs;
        main.never()
    }

    /// `UIKit.UITabBarController.isTabBarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTabBarHidden"))]
    pub fn is_tab_bar_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.isTabBarHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTabBarHidden", set))]
    pub fn set_is_tab_bar_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.setTabBarHidden(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setTabBarHidden(_:animated:)")
    )]
    pub fn set_tab_bar_hidden(&self, hidden: bool, animated: bool) {
        let _ = (hidden, animated);
        match self.absent {}
    }

    /// `UIKit.UITabBarController.contentLayoutGuide`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "contentLayoutGuide",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn content_layout_guide(&self, since: SinceIos26_0Catalyst26_0) -> UiLayoutGuide {
        let _ = since;
        match self.absent {}
    }
}
