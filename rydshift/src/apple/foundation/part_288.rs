// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Url {
    /// `Foundation.URL.moviesDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "moviesDirectory"))]
    pub fn movies_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.musicDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "musicDirectory"))]
    pub fn music_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.picturesDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "picturesDirectory"))]
    pub fn pictures_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.sharedPublicDirectory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sharedPublicDirectory")
    )]
    pub fn shared_public_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.trashDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trashDirectory"))]
    pub fn trash_directory(platform: Platform) -> Url {
        platform.never()
    }

    /// `Foundation.URL.init(for:in:appropriateFor:create:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(for:in:appropriateFor:create:)", throws)
    )]
    pub fn with_for_in_appropriate_for_create(
        platform: Platform,
        directory: FileManagerSearchPathDirectory,
        domain: FileManagerSearchPathDomainMask,
        url: Option<&Url>,
        should_create: bool,
    ) -> Result<Url, Error> {
        let _ = (directory, domain, url, should_create);
        platform.never()
    }

    /// `Foundation.URL.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URL.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.URL.init(fileReferenceLiteralResourceName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(fileReferenceLiteralResourceName:)")
    )]
    pub fn with_file_reference_literal_resource_name(platform: Platform, name: &str) -> Url {
        let _ = name;
        platform.never()
    }

    /// `Foundation.URL.formatted()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formatted()"))]
    pub fn formatted(&self) -> String {
        match self.absent {}
    }
}

impl Url {
    /// `Foundation.URL.resourceBytes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resourceBytes"))]
    pub fn resource_bytes(&self) -> UrlAsyncBytes {
        match self.absent {}
    }

    /// `Foundation.URL.init(resource:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(resource:)"))]
    pub fn with_resource(platform: Platform, resource: &UrlResource) -> Option<Url> {
        let _ = resource;
        platform.never()
    }
}

/// `Foundation.URL.AsyncBytes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URL.AsyncBytes")
)]
pub struct UrlAsyncBytes {
    pub(crate) absent: Absent,
}

impl Clone for UrlAsyncBytes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlAsyncBytes {
    /// `Foundation.URL.AsyncBytes.makeAsyncIterator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeAsyncIterator()"))]
    pub fn make_async_iterator(&self) -> UrlAsyncBytesAsyncIterator {
        match self.absent {}
    }
}

/// `Foundation.URL.AsyncBytes.AsyncIterator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URL.AsyncBytes.AsyncIterator")
)]
pub struct UrlAsyncBytesAsyncIterator {
    pub(crate) absent: Absent,
}

impl Clone for UrlAsyncBytesAsyncIterator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `Foundation.URLAuthenticationChallenge`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLAuthenticationChallenge")
)]
pub struct UrlAuthenticationChallenge {
    pub(crate) absent: Absent,
}

impl Clone for UrlAuthenticationChallenge {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlAuthenticationChallenge {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLAuthenticationChallenge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlAuthenticationChallenge> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlAuthenticationChallenge) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlAuthenticationChallenge {
    /// `Foundation.URLAuthenticationChallenge.protectionSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "protectionSpace"))]
    pub fn protection_space(&self) -> UrlProtectionSpace {
        match self.absent {}
    }

    /// `Foundation.URLAuthenticationChallenge.proposedCredential`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "proposedCredential"))]
    pub fn proposed_credential(&self) -> Option<UrlCredential> {
        match self.absent {}
    }

    /// `Foundation.URLAuthenticationChallenge.previousFailureCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "previousFailureCount"))]
    pub fn previous_failure_count(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.URLAuthenticationChallenge.failureResponse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "failureResponse"))]
    pub fn failure_response(&self) -> Option<UrlResponse> {
        match self.absent {}
    }

    /// `Foundation.URLAuthenticationChallenge.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UrlAuthenticationChallenge> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.URLAuthenticationChallenge.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UrlAuthenticationChallenge {
        platform.never()
    }
}
