// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiNavigationItem {
    /// `UIKit.UINavigationItem.largeSubtitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "largeSubtitle", available = "iOS 26.0, macCatalyst 26.0")
    )]
    pub fn large_subtitle(&self, since: SinceIos26_0Catalyst26_0) -> Option<String> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.largeSubtitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "largeSubtitle",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_large_subtitle(&self, since: SinceIos26_0Catalyst26_0, value: Option<&str>) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.largeSubtitleView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "largeSubtitleView",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn large_subtitle_view(&self, since: SinceIos26_0Catalyst26_0) -> Option<UiView> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.largeSubtitleView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "largeSubtitleView",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_large_subtitle_view(&self, since: SinceIos26_0Catalyst26_0, value: Option<&UiView>) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.prompt`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prompt"))]
    pub fn prompt(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.prompt`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prompt", set))]
    pub fn set_prompt(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.backBarButtonItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backBarButtonItem"))]
    pub fn back_bar_button_item(&self) -> Option<UiBarButtonItem> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.backBarButtonItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backBarButtonItem", set))]
    pub fn set_back_bar_button_item(&self, value: Option<&UiBarButtonItem>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.backButtonTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backButtonTitle"))]
    pub fn back_button_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.backButtonTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backButtonTitle", set))]
    pub fn set_back_button_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiNavigationItem {
    /// `UIKit.UINavigationItem.hidesBackButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesBackButton"))]
    pub fn hides_back_button(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.hidesBackButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesBackButton", set))]
    pub fn set_hides_back_button(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.setHidesBackButton(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setHidesBackButton(_:animated:)")
    )]
    pub fn set_hides_back_button_animated(&self, hides_back_button: bool, animated: bool) {
        let _ = (hides_back_button, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.backButtonDisplayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backButtonDisplayMode"))]
    pub fn back_button_display_mode(&self) -> UiNavigationItemBackButtonDisplayMode {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.backButtonDisplayMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backButtonDisplayMode", set)
    )]
    pub fn set_back_button_display_mode(&self, value: UiNavigationItemBackButtonDisplayMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.backAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backAction"))]
    pub fn back_action(&self) -> Option<UiAction> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.backAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backAction", set))]
    pub fn set_back_action(&self, value: Option<&UiAction>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.documentProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentProperties"))]
    pub fn document_properties(&self) -> Option<UiDocumentProperties> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.documentProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentProperties", set))]
    pub fn set_document_properties(&self, value: Option<&UiDocumentProperties>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.leftBarButtonItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftBarButtonItems"))]
    pub fn left_bar_button_items(&self) -> Option<Vec<UiBarButtonItem>> {
        match self.absent {}
    }
}
