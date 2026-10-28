// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiButtonConfiguration {
    /// Sets `UIKit.UIButton.Configuration.baseBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "baseBackgroundColor", set, main_actor)
    )]
    pub fn set_base_background_color(&mut self, main: MainThread, value: Option<&UiColor>) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", main_actor))]
    pub fn image(&self, main: MainThread) -> Option<UiImage> {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set, main_actor))]
    pub fn set_image(&mut self, main: MainThread, value: Option<&UiImage>) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.imageColorTransformer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "imageColorTransformer", main_actor)
    )]
    pub fn image_color_transformer(
        &self,
        main: MainThread,
    ) -> Option<UiConfigurationColorTransformer> {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.imageColorTransformer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "imageColorTransformer", set, main_actor)
    )]
    pub fn set_image_color_transformer(
        &mut self,
        main: MainThread,
        value: Option<&UiConfigurationColorTransformer>,
    ) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.preferredSymbolConfigurationForImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSymbolConfigurationForImage", main_actor)
    )]
    pub fn preferred_symbol_configuration_for_image(
        &self,
        main: MainThread,
    ) -> Option<UiImageSymbolConfiguration> {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.preferredSymbolConfigurationForImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSymbolConfigurationForImage", set, main_actor)
    )]
    pub fn set_preferred_symbol_configuration_for_image(
        &mut self,
        main: MainThread,
        value: Option<&UiImageSymbolConfiguration>,
    ) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.showsActivityIndicator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsActivityIndicator", main_actor)
    )]
    pub fn shows_activity_indicator(&self, main: MainThread) -> bool {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.showsActivityIndicator`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsActivityIndicator", set, main_actor)
    )]
    pub fn set_shows_activity_indicator(&mut self, main: MainThread, value: bool) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.activityIndicatorColorTransformer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "activityIndicatorColorTransformer", main_actor)
    )]
    pub fn activity_indicator_color_transformer(
        &self,
        main: MainThread,
    ) -> Option<UiConfigurationColorTransformer> {
        main.never()
    }
}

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
