// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIActivityItemProvider`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIActivityItemProvider"))]
pub struct UiActivityItemProvider {
    pub(crate) absent: Absent,
}

impl Clone for UiActivityItemProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiActivityItemProvider {
    /// The value as a `Foundation.Operation`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_operation(&self) -> Operation {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIActivityItemProvider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiActivityItemProvider> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiActivityItemProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiActivityItemProvider {
    /// `UIKit.UIActivityItemProvider.init(placeholderItem:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(placeholderItem:)"))]
    pub fn with_placeholder_item(
        platform: Platform,
        placeholder_item: &NsObject,
    ) -> UiActivityItemProvider {
        let _ = placeholder_item;
        platform.never()
    }

    /// `UIKit.UIActivityItemProvider.activityType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activityType"))]
    pub fn activity_type(&self) -> Option<UiActivityActivityType> {
        match self.absent {}
    }
}

/// `UIKit.UIActivityItemsConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIActivityItemsConfiguration", main_actor)
)]
pub struct UiActivityItemsConfiguration {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiActivityItemsConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiActivityItemsConfiguration {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIActivityItemsConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiActivityItemsConfiguration> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiActivityItemsConfiguration) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiActivityItemsConfiguration {
    /// `UIKit.UIActivityItemsConfiguration.supportedInteractions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportedInteractions"))]
    pub fn supported_interactions(&self) -> Vec<UiActivityItemsConfigurationInteraction> {
        match self.absent {}
    }

    /// Sets `UIKit.UIActivityItemsConfiguration.supportedInteractions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportedInteractions", set)
    )]
    pub fn set_supported_interactions(&self, value: &[&UiActivityItemsConfigurationInteraction]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIActivityItemsConfiguration.init(itemProviders:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(itemProviders:)"))]
    pub fn with_item_providers(
        main: MainThread,
        item_providers: &[&NsItemProvider],
    ) -> UiActivityItemsConfiguration {
        let _ = item_providers;
        main.never()
    }
}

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
