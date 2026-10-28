// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFont {
    /// `AppKit.NSFont.init(name:size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:size:)"))]
    pub fn with_name_size(platform: Platform, font_name: &str, font_size: f64) -> Option<NsFont> {
        let _ = (font_name, font_size);
        platform.never()
    }

    /// `AppKit.NSFont.init(descriptor:size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(descriptor:size:)"))]
    pub fn with_descriptor_size(
        platform: Platform,
        font_descriptor: &NsFontDescriptor,
        font_size: f64,
    ) -> Option<NsFont> {
        let _ = (font_descriptor, font_size);
        platform.never()
    }

    /// `AppKit.NSFont.init(descriptor:textTransform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(descriptor:textTransform:)")
    )]
    pub fn with_descriptor_text_transform(
        platform: Platform,
        font_descriptor: &NsFontDescriptor,
        text_transform: Option<&AffineTransform>,
    ) -> Option<NsFont> {
        let _ = (font_descriptor, text_transform);
        platform.never()
    }

    /// `AppKit.NSFont.userFont(ofSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "userFont(ofSize:)"))]
    pub fn user_font(platform: Platform, font_size: f64) -> Option<NsFont> {
        let _ = font_size;
        platform.never()
    }

    /// `AppKit.NSFont.userFixedPitchFont(ofSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "userFixedPitchFont(ofSize:)")
    )]
    pub fn user_fixed_pitch_font(platform: Platform, font_size: f64) -> Option<NsFont> {
        let _ = font_size;
        platform.never()
    }

    /// `AppKit.NSFont.setUser(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "setUser(_:)"))]
    pub fn set_user(platform: Platform, font: Option<&NsFont>) {
        let _ = font;
        platform.never()
    }

    /// `AppKit.NSFont.setUserFixedPitch(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "setUserFixedPitch(_:)")
    )]
    pub fn set_user_fixed_pitch(platform: Platform, font: Option<&NsFont>) {
        let _ = font;
        platform.never()
    }

    /// `AppKit.NSFont.systemFont(ofSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "systemFont(ofSize:)"))]
    pub fn system_font_of_size(platform: Platform, font_size: f64) -> NsFont {
        let _ = font_size;
        platform.never()
    }

    /// `AppKit.NSFont.boldSystemFont(ofSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "boldSystemFont(ofSize:)")
    )]
    pub fn bold_system_font(platform: Platform, font_size: f64) -> NsFont {
        let _ = font_size;
        platform.never()
    }

    /// `AppKit.NSFont.labelFont(ofSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "labelFont(ofSize:)"))]
    pub fn label_font(platform: Platform, font_size: f64) -> NsFont {
        let _ = font_size;
        platform.never()
    }
}

impl NsFont {
    /// `AppKit.NSFont.titleBarFont(ofSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "titleBarFont(ofSize:)")
    )]
    pub fn title_bar_font(platform: Platform, font_size: f64) -> NsFont {
        let _ = font_size;
        platform.never()
    }

    /// `AppKit.NSFont.menuFont(ofSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "menuFont(ofSize:)"))]
    pub fn menu_font(platform: Platform, font_size: f64) -> NsFont {
        let _ = font_size;
        platform.never()
    }

    /// `AppKit.NSFont.menuBarFont(ofSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "menuBarFont(ofSize:)"))]
    pub fn menu_bar_font(platform: Platform, font_size: f64) -> NsFont {
        let _ = font_size;
        platform.never()
    }

    /// `AppKit.NSFont.messageFont(ofSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "messageFont(ofSize:)"))]
    pub fn message_font(platform: Platform, font_size: f64) -> NsFont {
        let _ = font_size;
        platform.never()
    }

    /// `AppKit.NSFont.paletteFont(ofSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "paletteFont(ofSize:)"))]
    pub fn palette_font(platform: Platform, font_size: f64) -> NsFont {
        let _ = font_size;
        platform.never()
    }

    /// `AppKit.NSFont.toolTipsFont(ofSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "toolTipsFont(ofSize:)")
    )]
    pub fn tool_tips_font(platform: Platform, font_size: f64) -> NsFont {
        let _ = font_size;
        platform.never()
    }

    /// `AppKit.NSFont.controlContentFont(ofSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "controlContentFont(ofSize:)")
    )]
    pub fn control_content_font(platform: Platform, font_size: f64) -> NsFont {
        let _ = font_size;
        platform.never()
    }

    /// `AppKit.NSFont.systemFont(ofSize:weight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "systemFont(ofSize:weight:)")
    )]
    pub fn system_font_of_size_weight(
        platform: Platform,
        font_size: f64,
        weight: &NsFontWeight,
    ) -> NsFont {
        let _ = (font_size, weight);
        platform.never()
    }

    /// `AppKit.NSFont.monospacedDigitSystemFont(ofSize:weight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "monospacedDigitSystemFont(ofSize:weight:)")
    )]
    pub fn monospaced_digit_system_font(
        platform: Platform,
        font_size: f64,
        weight: &NsFontWeight,
    ) -> NsFont {
        let _ = (font_size, weight);
        platform.never()
    }

    /// `AppKit.NSFont.systemFont(ofSize:weight:width:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "systemFont(ofSize:weight:width:)")
    )]
    pub fn system_font_of_size_weight_width(
        platform: Platform,
        font_size: f64,
        weight: &NsFontWeight,
        width: &NsFontWidth,
    ) -> NsFont {
        let _ = (font_size, weight, width);
        platform.never()
    }
}
