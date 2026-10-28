// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColorPicker {
    /// `AppKit.NSColorPicker.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsColorPicker {
        platform.never()
    }
}

/// `AppKit.NSColorPickerTouchBarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSColorPickerTouchBarItem", main_actor)
)]
pub struct NsColorPickerTouchBarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsColorPickerTouchBarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsColorPickerTouchBarItem {
    /// The value as a `AppKit.NSTouchBarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_touch_bar_item(&self) -> NsTouchBarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSColorPickerTouchBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsColorPickerTouchBarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsColorPickerTouchBarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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

/// `AppKit.NSColorRenderingIntent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSColorRenderingIntent")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsColorRenderingIntent {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "absoluteColorimetric"))]
    AbsoluteColorimetric,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "relativeColorimetric"))]
    RelativeColorimetric,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "perceptual"))]
    Perceptual,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "saturation"))]
    Saturation,
}
