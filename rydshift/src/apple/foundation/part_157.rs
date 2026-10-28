// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsIndexSpecifier {
    /// `Foundation.NSIndexSpecifier.init(containerClassDescription:containerSpecifier:key:index:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(containerClassDescription:containerSpecifier:key:index:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_container_class_description_container_specifier_key_index(
        platform: Platform,
        class_desc: &NsScriptClassDescription,
        container: Option<&NsScriptObjectSpecifier>,
        property: &str,
        index: isize,
    ) -> NsIndexSpecifier {
        let _ = (class_desc, container, property, index);
        platform.never()
    }

    /// `Foundation.NSIndexSpecifier.index`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "index", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn index_(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.NSIndexSpecifier.index`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "index", set, available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn set_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSIndexSpecifier.init(containerSpecifier:key:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(containerSpecifier:key:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_container_specifier_key(
        platform: Platform,
        container: &NsScriptObjectSpecifier,
        property: &str,
    ) -> NsIndexSpecifier {
        let _ = (container, property);
        platform.never()
    }

    /// `Foundation.NSIndexSpecifier.init(containerClassDescription:containerSpecifier:key:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(containerClassDescription:containerSpecifier:key:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_container_class_description_container_specifier_key(
        platform: Platform,
        class_desc: &NsScriptClassDescription,
        container: Option<&NsScriptObjectSpecifier>,
        property: &str,
    ) -> NsIndexSpecifier {
        let _ = (class_desc, container, property);
        platform.never()
    }

    /// `Foundation.NSIndexSpecifier.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsIndexSpecifier> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSIndexSpecifier.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsIndexSpecifier {
        platform.never()
    }
}

/// `Foundation.NSItemProvider`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSItemProvider"))]
pub struct NsItemProvider {
    pub(crate) absent: Absent,
}

impl Clone for NsItemProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsItemProvider {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSItemProvider`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsItemProvider> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsItemProvider) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsItemProvider {
    /// `Foundation.NSItemProvider.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsItemProvider {
        platform.never()
    }

    /// `Foundation.NSItemProvider.registeredTypeIdentifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "registeredTypeIdentifiers"))]
    pub fn registered_type_identifiers(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSItemProvider.registeredTypeIdentifiers(fileOptions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "registeredTypeIdentifiers(fileOptions:)")
    )]
    pub fn registered_type_identifiers_file_options(
        &self,
        file_options: NsItemProviderFileOptions,
    ) -> Vec<String> {
        let _ = file_options;
        match self.absent {}
    }

    /// `Foundation.NSItemProvider.hasItemConformingToTypeIdentifier(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "hasItemConformingToTypeIdentifier(_:)")
    )]
    pub fn has_item_conforming_to_type_identifier(&self, type_identifier: &str) -> bool {
        let _ = type_identifier;
        match self.absent {}
    }

    /// `Foundation.NSItemProvider.hasRepresentationConforming(toTypeIdentifier:fileOptions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "hasRepresentationConforming(toTypeIdentifier:fileOptions:)"
        )
    )]
    pub fn has_representation_conforming(
        &self,
        type_identifier: &str,
        file_options: NsItemProviderFileOptions,
    ) -> bool {
        let _ = (type_identifier, file_options);
        match self.absent {}
    }

    /// `Foundation.NSItemProvider.suggestedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "suggestedName"))]
    pub fn suggested_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `Foundation.NSItemProvider.suggestedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "suggestedName", set))]
    pub fn set_suggested_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSItemProvider.init(object:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(object:)"))]
    pub fn with_object(platform: Platform, object: &AnyNsItemProviderWriting) -> NsItemProvider {
        let _ = object;
        platform.never()
    }

    /// `Foundation.NSItemProvider.registerObject(_:visibility:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "registerObject(_:visibility:)")
    )]
    pub fn register_object(
        &self,
        object: &AnyNsItemProviderWriting,
        visibility: NsItemProviderRepresentationVisibility,
    ) {
        let _ = (object, visibility);
        match self.absent {}
    }

    /// `Foundation.NSItemProvider.init(item:typeIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(item:typeIdentifier:)"))]
    pub fn with_item_type_identifier(
        platform: Platform,
        item: Option<&AnyNsSecureCoding>,
        type_identifier: Option<&str>,
    ) -> NsItemProvider {
        let _ = (item, type_identifier);
        platform.never()
    }
}
