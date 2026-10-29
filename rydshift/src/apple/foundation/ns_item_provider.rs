// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `Foundation.NSItemProvider.hasItemConformingToTypeIdentifier(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "hasItemConformingToTypeIdentifier(_:)")
    )]
    pub fn has_item_conforming_to_type_identifier(&self, type_identifier: &str) -> bool {
        let _ = type_identifier;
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

/// `any Foundation.NSItemProviderWriting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSItemProviderWriting")
)]
pub struct AnyNsItemProviderWriting {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsItemProviderWriting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsItemProviderWriting {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsItemProviderWriting) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.NSMutableArray`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMutableArray"))]
pub struct NsMutableArray {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableArray {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableArray {
    /// The value as a `Foundation.NSArray`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_array(&self) -> NsArray {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMutableArray`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableArray> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableArray) -> bool {
        let _ = other;
        match self.absent {}
    }
}
