// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.URLSessionDownloadTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLSessionDownloadTask")
)]
pub struct UrlSessionDownloadTask {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionDownloadTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionDownloadTask {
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

    /// The value, where `object` is a `Foundation.URLSessionDownloadTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionDownloadTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionDownloadTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlSessionDownloadTask {
    /// `Foundation.URLSessionDownloadTask.cancel(byProducingResumeData:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "cancel(byProducingResumeData:)", callback = "hopped")
    )]
    pub fn cancel(&self, completion_handler: Box<dyn FnMut(Option<Vec<u8>>)>) {
        let _ = completion_handler;
        match self.absent {}
    }
}

/// `Foundation.URLSession.ResponseDisposition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.URLSession.ResponseDisposition")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UrlSessionResponseDisposition(pub isize);

impl UrlSessionResponseDisposition {
    /// `Foundation.URLSession.ResponseDisposition.cancel`.
    pub const CANCEL: UrlSessionResponseDisposition = UrlSessionResponseDisposition(0);

    /// `Foundation.URLSession.ResponseDisposition.allow`.
    pub const ALLOW: UrlSessionResponseDisposition = UrlSessionResponseDisposition(1);

    /// `Foundation.URLSession.ResponseDisposition.becomeDownload`.
    pub const BECOME_DOWNLOAD: UrlSessionResponseDisposition = UrlSessionResponseDisposition(2);

    /// `Foundation.URLSession.ResponseDisposition.becomeStream`.
    pub const BECOME_STREAM: UrlSessionResponseDisposition = UrlSessionResponseDisposition(3);
}
