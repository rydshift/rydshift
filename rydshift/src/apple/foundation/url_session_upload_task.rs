// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.URLSessionUploadTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLSessionUploadTask")
)]
pub struct UrlSessionUploadTask {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionUploadTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionUploadTask {
    /// The value as a `Foundation.URLSessionDataTask`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_url_session_data_task(&self) -> UrlSessionDataTask {
        match self.absent {}
    }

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

    /// The value, where `object` is a `Foundation.URLSessionUploadTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionUploadTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionUploadTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlSessionUploadTask {
    /// `Foundation.URLSessionUploadTask.cancel(byProducingResumeData:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "cancel(byProducingResumeData:)", callback = "hopped")
    )]
    pub fn cancel(&self, completion_handler: Box<dyn FnMut(Option<Vec<u8>>)>) {
        let _ = completion_handler;
        match self.absent {}
    }
}

/// `any Foundation.URLSessionWebSocketDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.URLSessionWebSocketDelegate")
)]
pub struct AnyUrlSessionWebSocketDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyUrlSessionWebSocketDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUrlSessionWebSocketDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUrlSessionWebSocketDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUrlSessionWebSocketDelegate {
    /// An object that conforms to `Foundation.URLSessionWebSocketDelegate` by `value`'s impl of `UrlSessionWebSocketDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UrlSessionWebSocketDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUrlSessionWebSocketDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.URLSessionWebSocketDelegate`, which a type conforms to through an adapter: `AnyUrlSessionWebSocketDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.URLSessionWebSocketDelegate")
)]
pub trait UrlSessionWebSocketDelegate: Sized + 'static {}

/// `Foundation.URLSessionWebSocketTask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.URLSessionWebSocketTask")
)]
pub struct UrlSessionWebSocketTask {
    pub(crate) absent: Absent,
}

impl Clone for UrlSessionWebSocketTask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UrlSessionWebSocketTask {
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

    /// The value, where `object` is a `Foundation.URLSessionWebSocketTask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UrlSessionWebSocketTask> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UrlSessionWebSocketTask) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UrlSessionWebSocketTask {
    /// `Foundation.URLSessionWebSocketTask.cancel(with:reason:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancel(with:reason:)"))]
    pub fn cancel(&self, close_code: UrlSessionWebSocketTaskCloseCode, reason: Option<&[u8]>) {
        let _ = (close_code, reason);
        match self.absent {}
    }

    /// `Foundation.URLSessionWebSocketTask.maximumMessageSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumMessageSize"))]
    pub fn maximum_message_size(&self) -> isize {
        match self.absent {}
    }

    /// Sets `Foundation.URLSessionWebSocketTask.maximumMessageSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumMessageSize", set))]
    pub fn set_maximum_message_size(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.URLSessionWebSocketTask.closeCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "closeCode"))]
    pub fn close_code(&self) -> UrlSessionWebSocketTaskCloseCode {
        match self.absent {}
    }

    /// `Foundation.URLSessionWebSocketTask.closeReason`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "closeReason"))]
    pub fn close_reason(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }
}

/// `Foundation.URLSessionWebSocketTask.CloseCode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.URLSessionWebSocketTask.CloseCode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UrlSessionWebSocketTaskCloseCode(pub isize);
