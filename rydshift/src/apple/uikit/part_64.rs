// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiActivityItemsConfigurationInteraction {
    /// `UIKit.UIActivityItemsConfigurationInteraction.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UiActivityItemsConfigurationInteraction {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIActivityItemsConfigurationInteraction.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> UiActivityItemsConfigurationInteraction {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIActivityItemsConfigurationInteraction.share`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "share"))]
    pub fn share(platform: Platform) -> UiActivityItemsConfigurationInteraction {
        platform.never()
    }

    /// `UIKit.UIActivityItemsConfigurationInteraction.copy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "copy"))]
    pub fn copy(platform: Platform) -> UiActivityItemsConfigurationInteraction {
        platform.never()
    }
}

/// `UIKit.UIActivityItemsConfigurationMetadataKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIActivityItemsConfigurationMetadataKey")
)]
pub struct UiActivityItemsConfigurationMetadataKey {
    pub(crate) absent: Absent,
}

impl Clone for UiActivityItemsConfigurationMetadataKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiActivityItemsConfigurationMetadataKey {
    /// `UIKit.UIActivityItemsConfigurationMetadataKey.shareRecipients`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shareRecipients"))]
    pub fn share_recipients(platform: Platform) -> UiActivityItemsConfigurationMetadataKey {
        platform.never()
    }

    /// `UIKit.UIActivityItemsConfigurationMetadataKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UiActivityItemsConfigurationMetadataKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIActivityItemsConfigurationMetadataKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> UiActivityItemsConfigurationMetadataKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIActivityItemsConfigurationMetadataKey.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title"))]
    pub fn title(platform: Platform) -> UiActivityItemsConfigurationMetadataKey {
        platform.never()
    }

    /// `UIKit.UIActivityItemsConfigurationMetadataKey.messageBody`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "messageBody"))]
    pub fn message_body(platform: Platform) -> UiActivityItemsConfigurationMetadataKey {
        platform.never()
    }

    /// `UIKit.UIActivityItemsConfigurationMetadataKey.linkPresentationMetadata`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "linkPresentationMetadata")
    )]
    pub fn link_presentation_metadata(
        platform: Platform,
    ) -> UiActivityItemsConfigurationMetadataKey {
        platform.never()
    }

    /// `UIKit.UIActivityItemsConfigurationMetadataKey.collaborationModeRestrictions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "collaborationModeRestrictions")
    )]
    pub fn collaboration_mode_restrictions(
        platform: Platform,
    ) -> UiActivityItemsConfigurationMetadataKey {
        platform.never()
    }
}

/// `UIKit.UIActivityItemsConfigurationPreviewIntent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIActivityItemsConfigurationPreviewIntent")
)]
pub struct UiActivityItemsConfigurationPreviewIntent {
    pub(crate) absent: Absent,
}

impl Clone for UiActivityItemsConfigurationPreviewIntent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiActivityItemsConfigurationPreviewIntent {
    /// `UIKit.UIActivityItemsConfigurationPreviewIntent.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UiActivityItemsConfigurationPreviewIntent {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIActivityItemsConfigurationPreviewIntent.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> UiActivityItemsConfigurationPreviewIntent {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIActivityItemsConfigurationPreviewIntent.fullSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fullSize"))]
    pub fn full_size(platform: Platform) -> UiActivityItemsConfigurationPreviewIntent {
        platform.never()
    }

    /// `UIKit.UIActivityItemsConfigurationPreviewIntent.thumbnail`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "thumbnail"))]
    pub fn thumbnail(platform: Platform) -> UiActivityItemsConfigurationPreviewIntent {
        platform.never()
    }
}

/// `any UIKit.UIActivityItemsConfigurationProviding`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIActivityItemsConfigurationProviding")
)]
pub struct AnyUiActivityItemsConfigurationProviding {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiActivityItemsConfigurationProviding {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiActivityItemsConfigurationProviding {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiActivityItemsConfigurationProviding) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UIActivityItemsConfigurationReading`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIActivityItemsConfigurationReading", main_actor)
)]
pub struct AnyUiActivityItemsConfigurationReading {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiActivityItemsConfigurationReading {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiActivityItemsConfigurationReading {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiActivityItemsConfigurationReading) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIActivitySectionTypes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIActivitySectionTypes", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiActivitySectionTypes(pub usize);

impl std::ops::BitOr for UiActivitySectionTypes {
    type Output = UiActivitySectionTypes;

    fn bitor(self, other: UiActivitySectionTypes) -> UiActivitySectionTypes {
        UiActivitySectionTypes(self.0 | other.0)
    }
}
