// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiButtonConfiguration {
    /// `UIKit.UIButton.Configuration.imagePlacement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "imagePlacement", main_actor)
    )]
    pub fn image_placement(&self, main: MainThread) -> NsDirectionalRectEdge {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.imagePlacement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "imagePlacement", set, main_actor)
    )]
    pub fn set_image_placement(&mut self, main: MainThread, value: &NsDirectionalRectEdge) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.imagePadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imagePadding", main_actor))]
    pub fn image_padding(&self, main: MainThread) -> f64 {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.imagePadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "imagePadding", set, main_actor)
    )]
    pub fn set_image_padding(&mut self, main: MainThread, value: f64) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.titlePadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titlePadding", main_actor))]
    pub fn title_padding(&self, main: MainThread) -> f64 {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.titlePadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlePadding", set, main_actor)
    )]
    pub fn set_title_padding(&mut self, main: MainThread, value: f64) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.titleAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titleAlignment", main_actor)
    )]
    pub fn title_alignment(&self, main: MainThread) -> UiButtonConfigurationTitleAlignment {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.titleAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titleAlignment", set, main_actor)
    )]
    pub fn set_title_alignment(
        &mut self,
        main: MainThread,
        value: UiButtonConfigurationTitleAlignment,
    ) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.automaticallyUpdateForSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdateForSelection", main_actor)
    )]
    pub fn automatically_update_for_selection(&self, main: MainThread) -> bool {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.automaticallyUpdateForSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdateForSelection", set, main_actor)
    )]
    pub fn set_automatically_update_for_selection(&mut self, main: MainThread, value: bool) {
        let _ = value;
        main.never()
    }
}
