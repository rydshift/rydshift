// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIConfigurationStateCustomKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIConfigurationStateCustomKey")
)]
pub struct UiConfigurationStateCustomKey {
    pub(crate) absent: Absent,
}

impl Clone for UiConfigurationStateCustomKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiConfigurationStateCustomKey {
    /// `UIKit.UIConfigurationStateCustomKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UiConfigurationStateCustomKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIConfigurationStateCustomKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiConfigurationStateCustomKey {
        let _ = raw_value;
        platform.never()
    }
}

/// `UIKit.UIConfigurationTextAttributesTransformer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIConfigurationTextAttributesTransformer")
)]
pub struct UiConfigurationTextAttributesTransformer {
    pub(crate) absent: Absent,
}

impl Clone for UiConfigurationTextAttributesTransformer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiConfigurationTextAttributesTransformer {
    /// `UIKit.UIConfigurationTextAttributesTransformer.callAsFunction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "callAsFunction(_:)"))]
    pub fn call_as_function(&self, input: &AttributeContainer) -> AttributeContainer {
        let _ = input;
        match self.absent {}
    }
}

/// `UIKit.UIContentInsetsReference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIContentInsetsReference")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiContentInsetsReference {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "safeArea"))]
    SafeArea,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "layoutMargins"))]
    LayoutMargins,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "readableContent"))]
    ReadableContent,
}

/// `UIKit.UIContentSizeCategory`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIContentSizeCategory")
)]
pub struct UiContentSizeCategory {
    pub(crate) absent: Absent,
}

impl Clone for UiContentSizeCategory {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiContentSizeCategory {
    /// `UIKit.UIContentSizeCategory.isAccessibilityCategory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAccessibilityCategory"))]
    pub fn is_accessibility_category(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIContentSizeCategory.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiContentSizeCategory {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIContentSizeCategory.unspecified`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unspecified"))]
    pub fn unspecified(platform: Platform) -> UiContentSizeCategory {
        platform.never()
    }

    /// `UIKit.UIContentSizeCategory.extraSmall`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "extraSmall"))]
    pub fn extra_small(platform: Platform) -> UiContentSizeCategory {
        platform.never()
    }

    /// `UIKit.UIContentSizeCategory.small`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "small"))]
    pub fn small(platform: Platform) -> UiContentSizeCategory {
        platform.never()
    }

    /// `UIKit.UIContentSizeCategory.medium`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "medium"))]
    pub fn medium(platform: Platform) -> UiContentSizeCategory {
        platform.never()
    }

    /// `UIKit.UIContentSizeCategory.large`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "large"))]
    pub fn large(platform: Platform) -> UiContentSizeCategory {
        platform.never()
    }

    /// `UIKit.UIContentSizeCategory.extraLarge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "extraLarge"))]
    pub fn extra_large(platform: Platform) -> UiContentSizeCategory {
        platform.never()
    }

    /// `UIKit.UIContentSizeCategory.extraExtraLarge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "extraExtraLarge"))]
    pub fn extra_extra_large(platform: Platform) -> UiContentSizeCategory {
        platform.never()
    }

    /// `UIKit.UIContentSizeCategory.extraExtraExtraLarge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "extraExtraExtraLarge")
    )]
    pub fn extra_extra_extra_large(platform: Platform) -> UiContentSizeCategory {
        platform.never()
    }
}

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
