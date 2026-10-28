// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `UIKit.UIActivityItemProvider.activityViewController(_:subjectForActivityType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "activityViewController(_:subjectForActivityType:)")
    )]
    pub fn activity_view_controller_subject_for_activity_type(
        &self,
        activity_view_controller: &UiActivityViewController,
        activity_type: Option<&UiActivityActivityType>,
    ) -> String {
        let _ = (activity_view_controller, activity_type);
        match self.absent {}
    }

    /// `UIKit.UIActivityItemProvider.activityViewController(_:dataTypeIdentifierForActivityType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "activityViewController(_:dataTypeIdentifierForActivityType:)"
        )
    )]
    pub fn activity_view_controller_data_type_identifier_for_activity_type(
        &self,
        activity_view_controller: &UiActivityViewController,
        activity_type: Option<&UiActivityActivityType>,
    ) -> String {
        let _ = (activity_view_controller, activity_type);
        match self.absent {}
    }

    /// `UIKit.UIActivityItemProvider.activityViewController(_:thumbnailImageForActivityType:suggestedSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "activityViewController(_:thumbnailImageForActivityType:suggestedSize:)"
        )
    )]
    pub fn activity_view_controller_thumbnail_image_for_activity_type_suggested_size(
        &self,
        activity_view_controller: &UiActivityViewController,
        activity_type: Option<&UiActivityActivityType>,
        size: CgSize,
    ) -> Option<UiImage> {
        let _ = (activity_view_controller, activity_type, size);
        match self.absent {}
    }
}

/// `any UIKit.UIActivityItemSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIActivityItemSource")
)]
pub struct AnyUiActivityItemSource {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiActivityItemSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiActivityItemSource {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiActivityItemSource) -> bool {
        let _ = other;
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

    /// `UIKit.UIActivityItemsConfiguration.init(objects:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(objects:)"))]
    pub fn with_objects(
        main: MainThread,
        objects: &[&AnyNsItemProviderWriting],
    ) -> UiActivityItemsConfiguration {
        let _ = objects;
        main.never()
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

    /// `UIKit.UIActivityItemsConfiguration.itemProvidersForActivityItemsConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "itemProvidersForActivityItemsConfiguration")
    )]
    pub fn item_providers_for_activity_items_configuration(&self) -> Vec<NsItemProvider> {
        match self.absent {}
    }

    /// `UIKit.UIActivityItemsConfiguration.activityItemsConfigurationSupports(interaction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "activityItemsConfigurationSupports(interaction:)")
    )]
    pub fn activity_items_configuration_supports(
        &self,
        interaction: &UiActivityItemsConfigurationInteraction,
    ) -> bool {
        let _ = interaction;
        match self.absent {}
    }

    /// `UIKit.UIActivityItemsConfiguration.activityItemsConfigurationPreviewForItem(at:intent:suggestedSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "activityItemsConfigurationPreviewForItem(at:intent:suggestedSize:)"
        )
    )]
    pub fn activity_items_configuration_preview_for_item(
        &self,
        index: isize,
        intent: &UiActivityItemsConfigurationPreviewIntent,
        suggested_size: CgSize,
    ) -> Option<NsItemProvider> {
        let _ = (index, intent, suggested_size);
        match self.absent {}
    }

    /// `UIKit.UIActivityItemsConfiguration.applicationActivitiesForActivityItemsConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "applicationActivitiesForActivityItemsConfiguration")
    )]
    pub fn application_activities_for_activity_items_configuration(
        &self,
    ) -> Option<Vec<UiActivity>> {
        match self.absent {}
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
