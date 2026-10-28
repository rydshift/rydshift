// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Nsurl {
    /// `Foundation.NSURL.bookmarkData(withContentsOf:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "bookmarkData(withContentsOf:)", throws)
    )]
    pub fn bookmark_data_with_contents_of(
        platform: Platform,
        bookmark_file_url: &Url,
    ) -> Result<Vec<u8>, Error> {
        let _ = bookmark_file_url;
        platform.never()
    }

    /// `Foundation.NSURL.init(resolvingAliasFileAt:options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(resolvingAliasFileAt:options:)", throws)
    )]
    pub fn with_resolving_alias_file_at_options(
        platform: Platform,
        url: &Url,
        options: NsurlBookmarkResolutionOptions,
    ) -> Result<Nsurl, Error> {
        let _ = (url, options);
        platform.never()
    }

    /// `Foundation.NSURL.startAccessingSecurityScopedResource()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "startAccessingSecurityScopedResource()")
    )]
    pub fn start_accessing_security_scoped_resource(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.NSURL.stopAccessingSecurityScopedResource()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "stopAccessingSecurityScopedResource()")
    )]
    pub fn stop_accessing_security_scoped_resource(&self) {
        match self.absent {}
    }

    /// `Foundation.NSURL.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<Nsurl> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSURL.fileURL(withPathComponents:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "fileURL(withPathComponents:)")
    )]
    pub fn file_url_with_path_components(platform: Platform, components: &[&str]) -> Option<Url> {
        let _ = components;
        platform.never()
    }

    /// `Foundation.NSURL.pathComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathComponents"))]
    pub fn path_components(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `Foundation.NSURL.lastPathComponent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastPathComponent"))]
    pub fn last_path_component(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.pathExtension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathExtension"))]
    pub fn path_extension(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSURL.appendingPathComponent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "appendingPathComponent(_:)"))]
    pub fn appending_path_component(&self, path_component: &str) -> Option<Url> {
        let _ = path_component;
        match self.absent {}
    }
}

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
}

/// `Foundation.NSURL.BookmarkCreationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSURL.BookmarkCreationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsurlBookmarkCreationOptions(pub usize);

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

impl std::ops::BitOr for NsurlBookmarkCreationOptions {
    type Output = NsurlBookmarkCreationOptions;

    fn bitor(self, other: NsurlBookmarkCreationOptions) -> NsurlBookmarkCreationOptions {
        NsurlBookmarkCreationOptions(self.0 | other.0)
    }
}

/// `Foundation.NSURL.BookmarkResolutionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSURL.BookmarkResolutionOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsurlBookmarkResolutionOptions(pub usize);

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

impl std::ops::BitOr for NsurlBookmarkResolutionOptions {
    type Output = NsurlBookmarkResolutionOptions;

    fn bitor(self, other: NsurlBookmarkResolutionOptions) -> NsurlBookmarkResolutionOptions {
        NsurlBookmarkResolutionOptions(self.0 | other.0)
    }
}
