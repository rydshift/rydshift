// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any Foundation.URLSessionDataDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.URLSessionDataDelegate")
)]
pub struct AnyUrlSessionDataDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyUrlSessionDataDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUrlSessionDataDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUrlSessionDataDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUrlSessionDataDelegate {
    /// An object that conforms to `Foundation.URLSessionDataDelegate` by `value`'s impl of `UrlSessionDataDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UrlSessionDataDelegate>(main: MainThread, value: T) -> AnyUrlSessionDataDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.URLSessionDataDelegate`, which a type conforms to through an adapter: `AnyUrlSessionDataDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.URLSessionDataDelegate")
)]
pub trait UrlSessionDataDelegate: Sized + 'static {}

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

/// `Foundation.URLSession.DelayedRequestDisposition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.URLSession.DelayedRequestDisposition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UrlSessionDelayedRequestDisposition(pub isize);

impl UrlSessionDelayedRequestDisposition {
    /// `Foundation.URLSession.DelayedRequestDisposition.continueLoading`.
    pub const CONTINUE_LOADING: UrlSessionDelayedRequestDisposition =
        UrlSessionDelayedRequestDisposition(0);

    /// `Foundation.URLSession.DelayedRequestDisposition.useNewRequest`.
    pub const USE_NEW_REQUEST: UrlSessionDelayedRequestDisposition =
        UrlSessionDelayedRequestDisposition(1);

    /// `Foundation.URLSession.DelayedRequestDisposition.cancel`.
    pub const CANCEL: UrlSessionDelayedRequestDisposition = UrlSessionDelayedRequestDisposition(2);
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

/// `any Foundation.URLSessionDownloadDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.URLSessionDownloadDelegate")
)]
pub struct AnyUrlSessionDownloadDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyUrlSessionDownloadDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUrlSessionDownloadDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUrlSessionDownloadDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}
