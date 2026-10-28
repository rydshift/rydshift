// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFontMetrics {
    /// `UIKit.UIFontMetrics.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> UiFontMetrics {
        platform.never()
    }

    /// `UIKit.UIFontMetrics.init(forTextStyle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(forTextStyle:)"))]
    pub fn with_for_text_style(platform: Platform, text_style: &UiFontTextStyle) -> UiFontMetrics {
        let _ = text_style;
        platform.never()
    }

    /// `UIKit.UIFontMetrics.scaledFont(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scaledFont(for:)"))]
    pub fn scaled_font_for(&self, font: &UiFont) -> UiFont {
        let _ = font;
        match self.absent {}
    }

    /// `UIKit.UIFontMetrics.scaledFont(for:maximumPointSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scaledFont(for:maximumPointSize:)")
    )]
    pub fn scaled_font_for_maximum_point_size(
        &self,
        font: &UiFont,
        maximum_point_size: f64,
    ) -> UiFont {
        let _ = (font, maximum_point_size);
        match self.absent {}
    }

    /// `UIKit.UIFontMetrics.scaledFont(for:compatibleWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scaledFont(for:compatibleWith:)")
    )]
    pub fn scaled_font_for_compatible_with(
        &self,
        font: &UiFont,
        trait_collection: Option<&UiTraitCollection>,
    ) -> UiFont {
        let _ = (font, trait_collection);
        match self.absent {}
    }

    /// `UIKit.UIFontMetrics.scaledFont(for:maximumPointSize:compatibleWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scaledFont(for:maximumPointSize:compatibleWith:)")
    )]
    pub fn scaled_font_for_maximum_point_size_compatible_with(
        &self,
        font: &UiFont,
        maximum_point_size: f64,
        trait_collection: Option<&UiTraitCollection>,
    ) -> UiFont {
        let _ = (font, maximum_point_size, trait_collection);
        match self.absent {}
    }

    /// `UIKit.UIFontMetrics.scaledValue(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scaledValue(for:)"))]
    pub fn scaled_value_for(&self, value: f64) -> f64 {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFontMetrics.scaledValue(for:compatibleWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scaledValue(for:compatibleWith:)")
    )]
    pub fn scaled_value_for_compatible_with(
        &self,
        value: f64,
        trait_collection: Option<&UiTraitCollection>,
    ) -> f64 {
        let _ = (value, trait_collection);
        match self.absent {}
    }
}

/// `UIKit.UIFontPickerViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFontPickerViewController", main_actor)
)]
pub struct UiFontPickerViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFontPickerViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFontPickerViewController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFontPickerViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFontPickerViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFontPickerViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFontPickerViewController {
    /// `UIKit.UIFontPickerViewController.init(configuration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(configuration:)"))]
    pub fn with_configuration(
        main: MainThread,
        configuration: &UiFontPickerViewControllerConfiguration,
    ) -> UiFontPickerViewController {
        let _ = configuration;
        main.never()
    }

    /// `UIKit.UIFontPickerViewController.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration"))]
    pub fn configuration(&self) -> UiFontPickerViewControllerConfiguration {
        match self.absent {}
    }

    /// `UIKit.UIFontPickerViewController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiFontPickerViewControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIFontPickerViewController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiFontPickerViewControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFontPickerViewController.selectedFontDescriptor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedFontDescriptor"))]
    pub fn selected_font_descriptor(&self) -> Option<UiFontDescriptor> {
        match self.absent {}
    }

    /// Sets `UIKit.UIFontPickerViewController.selectedFontDescriptor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectedFontDescriptor", set)
    )]
    pub fn set_selected_font_descriptor(&self, value: Option<&UiFontDescriptor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFontPickerViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiFontPickerViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIFontPickerViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFontPickerViewController {
        main.never()
    }
}
