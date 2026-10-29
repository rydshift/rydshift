// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsItemProvider {
    /// `Foundation.NSItemProvider.init(contentsOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOf:)"))]
    pub fn with_contents_of(platform: Platform, file_url: Option<&Url>) -> Option<NsItemProvider> {
        let _ = file_url;
        platform.never()
    }

    /// `Foundation.NSItemProvider.errorDomain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "errorDomain"))]
    pub fn error_domain(platform: Platform) -> String {
        platform.never()
    }
}

/// `Foundation.NSItemProvider.ErrorCode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSItemProvider.ErrorCode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsItemProviderErrorCode(pub isize);

impl NsItemProviderErrorCode {
    /// `Foundation.NSItemProvider.ErrorCode.unknownError`.
    pub const UNKNOWN_ERROR: NsItemProviderErrorCode = NsItemProviderErrorCode(-1);

    /// `Foundation.NSItemProvider.ErrorCode.itemUnavailableError`.
    pub const ITEM_UNAVAILABLE_ERROR: NsItemProviderErrorCode = NsItemProviderErrorCode(-1000);

    /// `Foundation.NSItemProvider.ErrorCode.unexpectedValueClassError`.
    pub const UNEXPECTED_VALUE_CLASS_ERROR: NsItemProviderErrorCode =
        NsItemProviderErrorCode(-1100);

    /// `Foundation.NSItemProvider.ErrorCode.unavailableCoercionError`.
    pub const UNAVAILABLE_COERCION_ERROR: NsItemProviderErrorCode = NsItemProviderErrorCode(-1200);
}

/// `Foundation.NSItemProviderFileOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSItemProviderFileOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsItemProviderFileOptions(pub isize);

impl std::ops::BitOr for NsItemProviderFileOptions {
    type Output = NsItemProviderFileOptions;

    fn bitor(self, other: NsItemProviderFileOptions) -> NsItemProviderFileOptions {
        NsItemProviderFileOptions(self.0 | other.0)
    }
}

impl NsItemProviderFileOptions {
    /// `Foundation.NSItemProviderFileOptions.openInPlace`.
    pub const OPEN_IN_PLACE: NsItemProviderFileOptions = NsItemProviderFileOptions(1);
}

/// `any Foundation.NSItemProviderReading`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSItemProviderReading")
)]
pub struct AnyNsItemProviderReading {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsItemProviderReading {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsItemProviderReading {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsItemProviderReading) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.NSItemProviderRepresentationVisibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSItemProviderRepresentationVisibility")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsItemProviderRepresentationVisibility(pub isize);

impl NsItemProviderRepresentationVisibility {
    /// `Foundation.NSItemProviderRepresentationVisibility.all`.
    pub const ALL: NsItemProviderRepresentationVisibility =
        NsItemProviderRepresentationVisibility(0);

    /// `Foundation.NSItemProviderRepresentationVisibility.group`.
    pub const GROUP: NsItemProviderRepresentationVisibility =
        NsItemProviderRepresentationVisibility(2);

    /// `Foundation.NSItemProviderRepresentationVisibility.ownProcess`.
    pub const OWN_PROCESS: NsItemProviderRepresentationVisibility =
        NsItemProviderRepresentationVisibility(3);
}
