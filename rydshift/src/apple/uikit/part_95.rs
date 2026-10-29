// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiButtonConfiguration {
    /// `UIKit.UIButton.Configuration.plain()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "plain()", main_actor))]
    pub fn plain(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.tinted()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "tinted()", main_actor))]
    pub fn tinted(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.gray()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "gray()", main_actor))]
    pub fn gray(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.filled()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "filled()", main_actor))]
    pub fn filled(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.borderless()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "borderless()", main_actor)
    )]
    pub fn borderless(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.bordered()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "bordered()", main_actor)
    )]
    pub fn bordered(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.borderedTinted()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "borderedTinted()", main_actor)
    )]
    pub fn bordered_tinted(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.borderedProminent()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "borderedProminent()", main_actor)
    )]
    pub fn bordered_prominent(main: MainThread) -> UiButtonConfiguration {
        main.never()
    }

    /// `UIKit.UIButton.Configuration.updated(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updated(for:)", main_actor))]
    pub fn updated(&self, main: MainThread, button: &UiButton) -> UiButtonConfiguration {
        let _ = button;
        main.never()
    }

    /// `UIKit.UIButton.Configuration.background`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "background", main_actor))]
    pub fn background(&self, main: MainThread) -> UiBackgroundConfiguration {
        main.never()
    }
}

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
