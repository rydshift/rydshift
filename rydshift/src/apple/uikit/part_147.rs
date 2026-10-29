// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiCommandAlternate {
    /// `UIKit.UICommandAlternate.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UICommandAlternate.modifierFlags`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifierFlags"))]
    pub fn modifier_flags(&self) -> UiKeyModifierFlags {
        match self.absent {}
    }

    /// `UIKit.UICommandAlternate.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiCommandAlternate> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UICommandAlternate.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiCommandAlternate {
        main.never()
    }

    /// `UIKit.UICommandAlternate.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `UIKit.UICommandAlternate.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(main: MainThread) -> bool {
        main.never()
    }
}

/// `UIKit.UIConfigurationColorTransformer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIConfigurationColorTransformer")
)]
pub struct UiConfigurationColorTransformer {
    pub(crate) absent: Absent,
}

impl Clone for UiConfigurationColorTransformer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
