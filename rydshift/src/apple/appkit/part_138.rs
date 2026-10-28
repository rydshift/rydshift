// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColorPickerTouchBarItem {
    /// `AppKit.NSColorPickerTouchBarItem.colorPicker(withIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "colorPicker(withIdentifier:)")
    )]
    pub fn color_picker_with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsColorPickerTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSColorPickerTouchBarItem.textColorPicker(withIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "textColorPicker(withIdentifier:)")
    )]
    pub fn text_color_picker(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsColorPickerTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSColorPickerTouchBarItem.strokeColorPicker(withIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "strokeColorPicker(withIdentifier:)")
    )]
    pub fn stroke_color_picker(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsColorPickerTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSColorPickerTouchBarItem.colorPicker(withIdentifier:buttonImage:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "colorPicker(withIdentifier:buttonImage:)")
    )]
    pub fn color_picker_with_identifier_button_image(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
        image: &NsImage,
    ) -> NsColorPickerTouchBarItem {
        let _ = (identifier, image);
        main.never()
    }

    /// `AppKit.NSColorPickerTouchBarItem.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorPickerTouchBarItem.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorPickerTouchBarItem.showsAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsAlpha"))]
    pub fn shows_alpha(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorPickerTouchBarItem.showsAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsAlpha", set))]
    pub fn set_shows_alpha(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorPickerTouchBarItem.allowedColorSpaces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedColorSpaces"))]
    pub fn allowed_color_spaces(&self) -> Option<Vec<NsColorSpace>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorPickerTouchBarItem.allowedColorSpaces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedColorSpaces", set))]
    pub fn set_allowed_color_spaces(&self, value: Option<&[&NsColorSpace]>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsColorPickerTouchBarItem {
    /// `AppKit.NSColorPickerTouchBarItem.colorList`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorList"))]
    pub fn color_list(&self) -> Option<NsColorList> {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorPickerTouchBarItem.colorList`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorList", set))]
    pub fn set_color_list(&self, value: Option<&NsColorList>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorPickerTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel"))]
    pub fn customization_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorPickerTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel", set))]
    pub fn set_customization_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorPickerTouchBarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSColorPickerTouchBarItem.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSColorPickerTouchBarItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsColorPickerTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSColorPickerTouchBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsColorPickerTouchBarItem> {
        let _ = coder;
        main.never()
    }
}

/// `any AppKit.NSColorPickingCustom`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSColorPickingCustom")
)]
pub struct AnyNsColorPickingCustom {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsColorPickingCustom {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsColorPickingCustom {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsColorPickingCustom) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any AppKit.NSColorPickingDefault`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSColorPickingDefault")
)]
pub struct AnyNsColorPickingDefault {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsColorPickingDefault {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsColorPickingDefault {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsColorPickingDefault) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSColorRenderingIntent`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSColorRenderingIntent"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsColorRenderingIntent(pub isize);

impl NsColorRenderingIntent {
    /// `AppKit.NSColorRenderingIntent.default`.
    pub const DEFAULT: NsColorRenderingIntent = NsColorRenderingIntent(0);

    /// `AppKit.NSColorRenderingIntent.absoluteColorimetric`.
    pub const ABSOLUTE_COLORIMETRIC: NsColorRenderingIntent = NsColorRenderingIntent(1);

    /// `AppKit.NSColorRenderingIntent.relativeColorimetric`.
    pub const RELATIVE_COLORIMETRIC: NsColorRenderingIntent = NsColorRenderingIntent(2);

    /// `AppKit.NSColorRenderingIntent.perceptual`.
    pub const PERCEPTUAL: NsColorRenderingIntent = NsColorRenderingIntent(3);

    /// `AppKit.NSColorRenderingIntent.saturation`.
    pub const SATURATION: NsColorRenderingIntent = NsColorRenderingIntent(4);
}
