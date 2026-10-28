// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiButtonConfiguration {
    /// Sets `UIKit.UIButton.Configuration.activityIndicatorColorTransformer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "activityIndicatorColorTransformer", set, main_actor)
    )]
    pub fn set_activity_indicator_color_transformer(
        &mut self,
        main: MainThread,
        value: Option<&UiConfigurationColorTransformer>,
    ) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", main_actor))]
    pub fn title(&self, main: MainThread) -> Option<String> {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set, main_actor))]
    pub fn set_title(&mut self, main: MainThread, value: Option<&str>) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.attributedTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedTitle", main_actor)
    )]
    pub fn attributed_title(&self, main: MainThread) -> Option<AttributedString> {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.attributedTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedTitle", set, main_actor)
    )]
    pub fn set_attributed_title(&mut self, main: MainThread, value: Option<&AttributedString>) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.titleTextAttributesTransformer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titleTextAttributesTransformer", main_actor)
    )]
    pub fn title_text_attributes_transformer(
        &self,
        main: MainThread,
    ) -> Option<UiConfigurationTextAttributesTransformer> {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.titleTextAttributesTransformer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titleTextAttributesTransformer", set, main_actor)
    )]
    pub fn set_title_text_attributes_transformer(
        &mut self,
        main: MainThread,
        value: Option<&UiConfigurationTextAttributesTransformer>,
    ) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle", main_actor))]
    pub fn subtitle(&self, main: MainThread) -> Option<String> {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.subtitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subtitle", set, main_actor))]
    pub fn set_subtitle(&mut self, main: MainThread, value: Option<&str>) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.attributedSubtitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedSubtitle", main_actor)
    )]
    pub fn attributed_subtitle(&self, main: MainThread) -> Option<AttributedString> {
        main.never()
    }
}

impl UiButtonConfiguration {
    /// Sets `UIKit.UIButton.Configuration.attributedSubtitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedSubtitle", set, main_actor)
    )]
    pub fn set_attributed_subtitle(&mut self, main: MainThread, value: Option<&AttributedString>) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.subtitleTextAttributesTransformer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "subtitleTextAttributesTransformer", main_actor)
    )]
    pub fn subtitle_text_attributes_transformer(
        &self,
        main: MainThread,
    ) -> Option<UiConfigurationTextAttributesTransformer> {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.subtitleTextAttributesTransformer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "subtitleTextAttributesTransformer", set, main_actor)
    )]
    pub fn set_subtitle_text_attributes_transformer(
        &mut self,
        main: MainThread,
        value: Option<&UiConfigurationTextAttributesTransformer>,
    ) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.indicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indicator", main_actor))]
    pub fn indicator(&self, main: MainThread) -> UiButtonConfigurationIndicator {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.indicator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "indicator", set, main_actor)
    )]
    pub fn set_indicator(&mut self, main: MainThread, value: UiButtonConfigurationIndicator) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.indicatorColorTransformer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "indicatorColorTransformer", main_actor)
    )]
    pub fn indicator_color_transformer(
        &self,
        main: MainThread,
    ) -> Option<UiConfigurationColorTransformer> {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.indicatorColorTransformer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "indicatorColorTransformer", set, main_actor)
    )]
    pub fn set_indicator_color_transformer(
        &mut self,
        main: MainThread,
        value: Option<&UiConfigurationColorTransformer>,
    ) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets", main_actor))]
    pub fn content_insets(&self, main: MainThread) -> NsDirectionalEdgeInsets {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.contentInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentInsets", set, main_actor)
    )]
    pub fn set_content_insets(&mut self, main: MainThread, value: &NsDirectionalEdgeInsets) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.setDefaultContentInsets()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDefaultContentInsets()", main_actor)
    )]
    pub fn set_default_content_insets(&mut self, main: MainThread) {
        main.never()
    }
}
