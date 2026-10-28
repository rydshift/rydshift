// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiNavigationItem {
    /// `UIKit.UINavigationItem.titleView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleView"))]
    pub fn title_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.titleView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titleView", set))]
    pub fn set_title_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.subtitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "subtitle", available = "iOS 26.0, macCatalyst 26.0")
    )]
    pub fn subtitle(&self, since: SinceIos26_0Catalyst26_0) -> Option<String> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.subtitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "subtitle", set, available = "iOS 26.0, macCatalyst 26.0")
    )]
    pub fn set_subtitle(&self, since: SinceIos26_0Catalyst26_0, value: Option<&str>) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.subtitleView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "subtitleView", available = "iOS 26.0, macCatalyst 26.0")
    )]
    pub fn subtitle_view(&self, since: SinceIos26_0Catalyst26_0) -> Option<UiView> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.subtitleView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "subtitleView",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_subtitle_view(&self, since: SinceIos26_0Catalyst26_0, value: Option<&UiView>) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.largeTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "largeTitle", available = "iOS 26.0, macCatalyst 26.0")
    )]
    pub fn large_title(&self, since: SinceIos26_0Catalyst26_0) -> Option<String> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.largeTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "largeTitle",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_large_title(&self, since: SinceIos26_0Catalyst26_0, value: Option<&str>) {
        let _ = (since, value);
        match self.absent {}
    }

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
}

impl UiNavigationItem {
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
}
