// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIActivityItemsConfigurationInteraction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIActivityItemsConfigurationInteraction")
)]
pub struct UiActivityItemsConfigurationInteraction {
    pub(crate) absent: Absent,
}

impl Clone for UiActivityItemsConfigurationInteraction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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

/// `UIKit.UIActivitySectionTypes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIActivitySectionTypes")
)]
pub struct UiActivitySectionTypes {
    pub(crate) absent: Absent,
}

impl Clone for UiActivitySectionTypes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiActivitySectionTypes {
    /// `UIKit.UIActivitySectionTypes.peopleSuggestions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "peopleSuggestions"))]
    pub fn people_suggestions(platform: Platform) -> UiActivitySectionTypes {
        platform.never()
    }
}
