// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIFontPickerViewController.Configuration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFontPickerViewController.Configuration", main_actor)
)]
pub struct UiFontPickerViewControllerConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFontPickerViewControllerConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFontPickerViewControllerConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFontPickerViewController.Configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFontPickerViewControllerConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFontPickerViewControllerConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFontPickerViewControllerConfiguration {
    /// `UIKit.UIFontPickerViewController.Configuration.includeFaces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "includeFaces"))]
    pub fn include_faces(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIFontPickerViewController.Configuration.includeFaces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "includeFaces", set))]
    pub fn set_include_faces(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFontPickerViewController.Configuration.displayUsingSystemFont`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayUsingSystemFont"))]
    pub fn display_using_system_font(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIFontPickerViewController.Configuration.displayUsingSystemFont`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "displayUsingSystemFont", set)
    )]
    pub fn set_display_using_system_font(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFontPickerViewController.Configuration.filteredTraits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filteredTraits"))]
    pub fn filtered_traits(&self) -> UiFontDescriptorSymbolicTraits {
        match self.absent {}
    }

    /// Sets `UIKit.UIFontPickerViewController.Configuration.filteredTraits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "filteredTraits", set))]
    pub fn set_filtered_traits(&self, value: &UiFontDescriptorSymbolicTraits) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFontPickerViewController.Configuration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFontPickerViewControllerConfiguration {
        main.never()
    }
}

/// `UIKit.UIFont.TextStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIFont.TextStyle"))]
pub struct UiFontTextStyle {
    pub(crate) absent: Absent,
}

impl Clone for UiFontTextStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFontTextStyle {
    /// `UIKit.UIFont.TextStyle.metrics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "metrics"))]
    pub fn metrics(&self) -> UiFontMetrics {
        match self.absent {}
    }

    /// `UIKit.UIFont.TextStyle.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiFontTextStyle {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.largeTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "largeTitle"))]
    pub fn large_title(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.extraLargeTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "extraLargeTitle"))]
    pub fn extra_large_title(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.extraLargeTitle2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "extraLargeTitle2"))]
    pub fn extra_large_title2(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.title1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title1"))]
    pub fn title1(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.title2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title2"))]
    pub fn title2(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.title3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title3"))]
    pub fn title3(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.headline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "headline"))]
    pub fn headline(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }

    /// `UIKit.UIFont.TextStyle.subheadline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "subheadline"))]
    pub fn subheadline(platform: Platform) -> UiFontTextStyle {
        platform.never()
    }
}
