// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiButtonConfiguration {
    /// Sets `UIKit.UIButton.Configuration.background`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "background", set, main_actor)
    )]
    pub fn set_background(&mut self, main: MainThread, value: &UiBackgroundConfiguration) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.cornerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerStyle", main_actor))]
    pub fn corner_style(&self, main: MainThread) -> UiButtonConfigurationCornerStyle {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.cornerStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "cornerStyle", set, main_actor)
    )]
    pub fn set_corner_style(&mut self, main: MainThread, value: UiButtonConfigurationCornerStyle) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.buttonSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "buttonSize", main_actor))]
    pub fn button_size(&self, main: MainThread) -> UiButtonConfigurationSize {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.buttonSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "buttonSize", set, main_actor)
    )]
    pub fn set_button_size(&mut self, main: MainThread, value: UiButtonConfigurationSize) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.macIdiomStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "macIdiomStyle", main_actor))]
    pub fn mac_idiom_style(&self, main: MainThread) -> UiButtonConfigurationMacIdiomStyle {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.macIdiomStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "macIdiomStyle", set, main_actor)
    )]
    pub fn set_mac_idiom_style(
        &mut self,
        main: MainThread,
        value: UiButtonConfigurationMacIdiomStyle,
    ) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.baseForegroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "baseForegroundColor", main_actor)
    )]
    pub fn base_foreground_color(&self, main: MainThread) -> Option<UiColor> {
        main.never()
    }

    /// Sets `UIKit.UIButton.Configuration.baseForegroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "baseForegroundColor", set, main_actor)
    )]
    pub fn set_base_foreground_color(&mut self, main: MainThread, value: Option<&UiColor>) {
        let _ = value;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.baseBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "baseBackgroundColor", main_actor)
    )]
    pub fn base_background_color(&self, main: MainThread) -> Option<UiColor> {
        main.never()
    }
}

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
