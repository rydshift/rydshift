// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiContentSizeCategory {
    /// `UIKit.UIContentSizeCategory.accessibilityMedium`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityMedium")
    )]
    pub fn accessibility_medium(platform: Platform) -> UiContentSizeCategory {
        platform.never()
    }

    /// `UIKit.UIContentSizeCategory.accessibilityLarge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "accessibilityLarge"))]
    pub fn accessibility_large(platform: Platform) -> UiContentSizeCategory {
        platform.never()
    }

    /// `UIKit.UIContentSizeCategory.accessibilityExtraLarge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityExtraLarge")
    )]
    pub fn accessibility_extra_large(platform: Platform) -> UiContentSizeCategory {
        platform.never()
    }

    /// `UIKit.UIContentSizeCategory.accessibilityExtraExtraLarge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityExtraExtraLarge")
    )]
    pub fn accessibility_extra_extra_large(platform: Platform) -> UiContentSizeCategory {
        platform.never()
    }

    /// `UIKit.UIContentSizeCategory.accessibilityExtraExtraExtraLarge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "accessibilityExtraExtraExtraLarge")
    )]
    pub fn accessibility_extra_extra_extra_large(platform: Platform) -> UiContentSizeCategory {
        platform.never()
    }

    /// `UIKit.UIContentSizeCategory.didChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeNotification")
    )]
    pub fn did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIContentSizeCategory.newValueUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "newValueUserInfoKey")
    )]
    pub fn new_value_user_info_key(platform: Platform) -> String {
        platform.never()
    }
}

/// `any UIKit.UIContentSizeCategoryAdjusting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIContentSizeCategoryAdjusting", main_actor)
)]
pub struct AnyUiContentSizeCategoryAdjusting {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiContentSizeCategoryAdjusting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiContentSizeCategoryAdjusting {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiContentSizeCategoryAdjusting) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIContentUnavailableConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIContentUnavailableConfiguration")
)]
pub struct UiContentUnavailableConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiContentUnavailableConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiContentUnavailableConfiguration {
    /// `UIKit.UIContentUnavailableConfiguration.empty()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "empty()"))]
    pub fn empty(platform: Platform) -> UiContentUnavailableConfiguration {
        platform.never()
    }

    /// `UIKit.UIContentUnavailableConfiguration.loading()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "loading()"))]
    pub fn loading(platform: Platform) -> UiContentUnavailableConfiguration {
        platform.never()
    }

    /// `UIKit.UIContentUnavailableConfiguration.search()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "search()"))]
    pub fn search(platform: Platform) -> UiContentUnavailableConfiguration {
        platform.never()
    }

    /// `UIKit.UIContentUnavailableConfiguration.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&mut self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.imageProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageProperties"))]
    pub fn image_properties(&self) -> UiContentUnavailableConfigurationImageProperties {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.imageProperties`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageProperties", set))]
    pub fn set_image_properties(
        &mut self,
        value: &UiContentUnavailableConfigurationImageProperties,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text"))]
    pub fn text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIContentUnavailableConfiguration.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text", set))]
    pub fn set_text(&mut self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIContentUnavailableConfiguration.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText"))]
    pub fn attributed_text(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }
}
