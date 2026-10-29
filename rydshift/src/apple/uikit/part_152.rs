// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiConfigurationColorTransformer {
    /// `UIKit.UIConfigurationColorTransformer.callAsFunction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "callAsFunction(_:)"))]
    pub fn call_as_function(&self, input: &UiColor) -> UiColor {
        let _ = input;
        match self.absent {}
    }

    /// `UIKit.UIConfigurationColorTransformer.grayscale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "grayscale"))]
    pub fn grayscale(platform: Platform) -> UiConfigurationColorTransformer {
        platform.never()
    }

    /// `UIKit.UIConfigurationColorTransformer.preferredTint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "preferredTint"))]
    pub fn preferred_tint(platform: Platform) -> UiConfigurationColorTransformer {
        platform.never()
    }

    /// `UIKit.UIConfigurationColorTransformer.monochromeTint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "monochromeTint"))]
    pub fn monochrome_tint(platform: Platform) -> UiConfigurationColorTransformer {
        platform.never()
    }
}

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

/// `any UIKit.UIContentContainer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIContentContainer", main_actor)
)]
pub struct AnyUiContentContainer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiContentContainer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiContentContainer {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiContentContainer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIContentInsetsReference`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIContentInsetsReference"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiContentInsetsReference(pub isize);

impl UiContentInsetsReference {
    /// `UIKit.UIContentInsetsReference.automatic`.
    pub const AUTOMATIC: UiContentInsetsReference = UiContentInsetsReference(0);

    /// `UIKit.UIContentInsetsReference.none`.
    pub const NONE: UiContentInsetsReference = UiContentInsetsReference(1);

    /// `UIKit.UIContentInsetsReference.safeArea`.
    pub const SAFE_AREA: UiContentInsetsReference = UiContentInsetsReference(2);

    /// `UIKit.UIContentInsetsReference.layoutMargins`.
    pub const LAYOUT_MARGINS: UiContentInsetsReference = UiContentInsetsReference(3);

    /// `UIKit.UIContentInsetsReference.readableContent`.
    pub const READABLE_CONTENT: UiContentInsetsReference = UiContentInsetsReference(4);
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
