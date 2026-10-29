// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiNavigationItem {
    /// `UIKit.UINavigationItem.attributedTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "attributedTitle",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn attributed_title(&self, since: SinceIos26_0Catalyst26_0) -> Option<AttributedString> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.attributedTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "attributedTitle",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_attributed_title(
        &self,
        since: SinceIos26_0Catalyst26_0,
        value: Option<&AttributedString>,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.attributedSubtitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "attributedSubtitle",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn attributed_subtitle(&self, since: SinceIos26_0Catalyst26_0) -> Option<AttributedString> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.attributedSubtitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "attributedSubtitle",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_attributed_subtitle(
        &self,
        since: SinceIos26_0Catalyst26_0,
        value: Option<&AttributedString>,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.largeAttributedSubtitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "largeAttributedSubtitle",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn large_attributed_subtitle(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) -> Option<AttributedString> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.largeAttributedSubtitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "largeAttributedSubtitle",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_large_attributed_subtitle(
        &self,
        since: SinceIos26_0Catalyst26_0,
        value: Option<&AttributedString>,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.renameDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "renameDelegate"))]
    pub fn rename_delegate(&self) -> Option<AnyUiNavigationItemRenameDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.renameDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "renameDelegate", set))]
    pub fn set_rename_delegate(&self, value: Option<&AnyUiNavigationItemRenameDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.init(title:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(title:)"))]
    pub fn with_title(main: MainThread, title: &str) -> UiNavigationItem {
        let _ = title;
        main.never()
    }

    /// `UIKit.UINavigationItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiNavigationItem> {
        let _ = coder;
        main.never()
    }
}

impl UiNavigationItem {
    /// `UIKit.UINavigationItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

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
}
