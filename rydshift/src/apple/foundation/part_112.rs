// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlSessionConfiguration {
    /// `Foundation.URLSessionConfiguration.urlCache`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "urlCache"))]
    pub fn url_cache(&self) -> Option<UrlCache> {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.urlCache`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "urlCache", set))]
    pub fn set_url_cache(&self, value: Option<&UrlCache>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.usesClassicLoadingMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "usesClassicLoadingMode",
            available = "macOS 15.4, iOS 18.4, macCatalyst 18.4"
        )
    )]
    pub fn uses_classic_loading_mode(&self, since: SinceMacos15_4Ios18_4Catalyst18_4) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.usesClassicLoadingMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "usesClassicLoadingMode",
            set,
            available = "macOS 15.4, iOS 18.4, macCatalyst 18.4"
        )
    )]
    pub fn set_uses_classic_loading_mode(
        &self,
        since: SinceMacos15_4Ios18_4Catalyst18_4,
        value: bool,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `Foundation.URLSessionConfiguration.enablesEarlyData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "enablesEarlyData",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn enables_early_data(&self, since: Since26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionConfiguration.enablesEarlyData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "enablesEarlyData",
            set,
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_enables_early_data(&self, since: Since26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }
}

/// `Foundation.URLSessionDataTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLSessionDataTask")
)]
pub struct UrlSessionDataTask {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionDataTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionDataTask {
    /// The value as a `Foundation.URLSessionTask`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_url_session_task(&self) -> UrlSessionTask {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLSessionDataTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionDataTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionDataTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `Foundation.URLSession.DataTaskPublisher`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.URLSession.DataTaskPublisher")
)]
pub struct UrlSessionDataTaskPublisher {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionDataTaskPublisher {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionDataTaskPublisher {
    /// `Foundation.URLSession.DataTaskPublisher.request`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "request"))]
    pub fn request(&self) -> UrlRequest {
        match self.absent {}
    }

    /// `Foundation.URLSession.DataTaskPublisher.session`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "session"))]
    pub fn session(&self) -> UrlSession {
        match self.absent {}
    }

    /// `Foundation.URLSession.DataTaskPublisher.init(request:session:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(request:session:)"))]
    pub fn with_request_session(
        platform: Platform,
        request: &UrlRequest,
        session: &UrlSession,
    ) -> UrlSessionDataTaskPublisher {
        let _ = (request, session);
        platform.never()
    }
}

/// `any Foundation.URLSessionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.URLSessionDelegate")
)]
pub struct AnyUrlSessionDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyUrlSessionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUrlSessionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUrlSessionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUrlSessionDelegate {
    /// An object that conforms to `Foundation.URLSessionDelegate` by `value`'s impl of `UrlSessionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UrlSessionDelegate>(main: MainThread, value: T) -> AnyUrlSessionDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.URLSessionDelegate`, which a type conforms to through an adapter: `AnyUrlSessionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.URLSessionDelegate")
)]
pub trait UrlSessionDelegate: Sized + 'static {}
