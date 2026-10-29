// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `any Foundation.URLSessionStreamDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.URLSessionStreamDelegate")
)]
pub struct AnyUrlSessionStreamDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyUrlSessionStreamDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUrlSessionStreamDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUrlSessionStreamDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUrlSessionStreamDelegate {
    /// An object that conforms to `Foundation.URLSessionStreamDelegate` by `value`'s impl of `UrlSessionStreamDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UrlSessionStreamDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUrlSessionStreamDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.URLSessionStreamDelegate`, which a type conforms to through an adapter: `AnyUrlSessionStreamDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.URLSessionStreamDelegate")
)]
pub trait UrlSessionStreamDelegate: Sized + 'static {}

/// `Foundation.URLSessionStreamTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLSessionStreamTask")
)]
pub struct UrlSessionStreamTask {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionStreamTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionStreamTask {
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

    /// The value, where `object` is a `Foundation.URLSessionStreamTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionStreamTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionStreamTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlSessionStreamTask {
    /// `Foundation.URLSessionStreamTask.write(_:timeout:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "write(_:timeout:)", throws, async)
    )]
    pub fn write(&self, data: &[u8], timeout: f64) -> Pending<Result<(), Error>> {
        let _ = (data, timeout);
        match self.absent {}
    }

    /// `Foundation.URLSessionStreamTask.captureStreams()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "captureStreams()"))]
    pub fn capture_streams(&self) {
        match self.absent {}
    }

    /// `Foundation.URLSessionStreamTask.closeWrite()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "closeWrite()"))]
    pub fn close_write(&self) {
        match self.absent {}
    }

    /// `Foundation.URLSessionStreamTask.closeRead()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "closeRead()"))]
    pub fn close_read(&self) {
        match self.absent {}
    }

    /// `Foundation.URLSessionStreamTask.startSecureConnection()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startSecureConnection()"))]
    pub fn start_secure_connection(&self) {
        match self.absent {}
    }
}

/// `Foundation.URLSessionTask`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.URLSessionTask"))]
pub struct UrlSessionTask {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionTask {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.URLSessionTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}
