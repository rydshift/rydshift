// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIActivityViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIActivityViewController", main_actor)
)]
pub struct UiActivityViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiActivityViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiActivityViewController {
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

    /// The value, where `object` is a `UIKit.UIActivityViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiActivityViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiActivityViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
