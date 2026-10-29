// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Nsurl {
    /// `Foundation.NSURL.appendingPathComponent(_:isDirectory:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "appendingPathComponent(_:isDirectory:)")
    )]
    pub fn appending_path_component_is_directory(
        &self,
        path_component: &str,
        is_directory: bool,
    ) -> Option<Url> {
        let _ = (path_component, is_directory);
        match self.absent {}
    }

    /// `Foundation.NSURL.deletingLastPathComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "deletingLastPathComponent"))]
    pub fn deleting_last_path_component(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSURL.appendingPathExtension(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendingPathExtension(_:)"))]
    pub fn appending_path_extension(&self, path_extension: &str) -> Option<Url> {
        let _ = path_extension;
        match self.absent {}
    }

    /// `Foundation.NSURL.deletingPathExtension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "deletingPathExtension"))]
    pub fn deleting_path_extension(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSURL.standardizingPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardizingPath"))]
    pub fn standardizing_path(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSURL.resolvingSymlinksInPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resolvingSymlinksInPath"))]
    pub fn resolving_symlinks_in_path(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `Foundation.NSURL.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Nsurl {
        platform.never()
    }

    /// `Foundation.NSURL.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSURL.readableTypeIdentifiersForItemProvider`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "readableTypeIdentifiersForItemProvider")
    )]
    pub fn readable_type_identifiers_for_item_provider(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSURL.object(withItemProviderData:typeIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "object(withItemProviderData:typeIdentifier:)",
            throws
        )
    )]
    pub fn object(platform: Platform, data: &[u8], type_identifier: &str) -> Result<Nsurl, Error> {
        let _ = (data, type_identifier);
        platform.never()
    }
}

impl Nsurl {
    /// `Foundation.NSURL.writableTypeIdentifiersForItemProvider`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "writableTypeIdentifiersForItemProvider")
    )]
    pub fn writable_type_identifiers_for_item_provider(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `Foundation.NSURL.itemProviderVisibilityForRepresentation(withTypeIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "itemProviderVisibilityForRepresentation(withTypeIdentifier:)"
        )
    )]
    pub fn item_provider_visibility_for_representation(
        platform: Platform,
        type_identifier: &str,
    ) -> NsItemProviderRepresentationVisibility {
        let _ = type_identifier;
        platform.never()
    }

    /// `Foundation.NSURL.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSURL.BookmarkCreationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSURL.BookmarkCreationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsurlBookmarkCreationOptions(pub usize);

impl std::ops::BitOr for NsurlBookmarkCreationOptions {
    type Output = NsurlBookmarkCreationOptions;

    fn bitor(self, other: NsurlBookmarkCreationOptions) -> NsurlBookmarkCreationOptions {
        NsurlBookmarkCreationOptions(self.0 | other.0)
    }
}

impl NsurlBookmarkCreationOptions {
    /// `Foundation.NSURL.BookmarkCreationOptions.minimalBookmark`.
    pub const MINIMAL_BOOKMARK: NsurlBookmarkCreationOptions = NsurlBookmarkCreationOptions(512);

    /// `Foundation.NSURL.BookmarkCreationOptions.suitableForBookmarkFile`.
    pub const SUITABLE_FOR_BOOKMARK_FILE: NsurlBookmarkCreationOptions =
        NsurlBookmarkCreationOptions(1024);

    /// `Foundation.NSURL.BookmarkCreationOptions.withSecurityScope`.
    pub const WITH_SECURITY_SCOPE: NsurlBookmarkCreationOptions =
        NsurlBookmarkCreationOptions(2048);

    /// `Foundation.NSURL.BookmarkCreationOptions.securityScopeAllowOnlyReadAccess`.
    pub const SECURITY_SCOPE_ALLOW_ONLY_READ_ACCESS: NsurlBookmarkCreationOptions =
        NsurlBookmarkCreationOptions(4096);

    /// `Foundation.NSURL.BookmarkCreationOptions.withoutImplicitSecurityScope`.
    pub const WITHOUT_IMPLICIT_SECURITY_SCOPE: NsurlBookmarkCreationOptions =
        NsurlBookmarkCreationOptions(536870912);
}

/// `Foundation.NSURL.BookmarkResolutionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSURL.BookmarkResolutionOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsurlBookmarkResolutionOptions(pub usize);

impl std::ops::BitOr for NsurlBookmarkResolutionOptions {
    type Output = NsurlBookmarkResolutionOptions;

    fn bitor(self, other: NsurlBookmarkResolutionOptions) -> NsurlBookmarkResolutionOptions {
        NsurlBookmarkResolutionOptions(self.0 | other.0)
    }
}

impl NsurlBookmarkResolutionOptions {
    /// `Foundation.NSURL.BookmarkResolutionOptions.withoutUI`.
    pub const WITHOUT_UI: NsurlBookmarkResolutionOptions = NsurlBookmarkResolutionOptions(256);

    /// `Foundation.NSURL.BookmarkResolutionOptions.withoutMounting`.
    pub const WITHOUT_MOUNTING: NsurlBookmarkResolutionOptions =
        NsurlBookmarkResolutionOptions(512);

    /// `Foundation.NSURL.BookmarkResolutionOptions.withSecurityScope`.
    pub const WITH_SECURITY_SCOPE: NsurlBookmarkResolutionOptions =
        NsurlBookmarkResolutionOptions(1024);

    /// `Foundation.NSURL.BookmarkResolutionOptions.withoutImplicitStartAccessing`.
    pub const WITHOUT_IMPLICIT_START_ACCESSING: NsurlBookmarkResolutionOptions =
        NsurlBookmarkResolutionOptions(32768);
}

/// `Foundation.NSURLComponents`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSURLComponents"))]
pub struct NsurlComponents {
    pub(crate) absent: Absent,
}

impl Clone for NsurlComponents {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsurlComponents {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSURLComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsurlComponents> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsurlComponents) -> bool {
        let _ = other;
        match self.absent {}
    }
}
