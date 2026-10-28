// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsurlConnection {
    /// `Foundation.NSURLConnection.originalRequest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "originalRequest"))]
    pub fn original_request(&self) -> UrlRequest {
        match self.absent {}
    }

    /// `Foundation.NSURLConnection.currentRequest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentRequest"))]
    pub fn current_request(&self) -> UrlRequest {
        match self.absent {}
    }

    /// `Foundation.NSURLConnection.start()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "start()"))]
    pub fn start(&self) {
        match self.absent {}
    }

    /// `Foundation.NSURLConnection.cancel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancel()"))]
    pub fn cancel(&self) {
        match self.absent {}
    }

    /// `Foundation.NSURLConnection.schedule(in:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "schedule(in:forMode:)"))]
    pub fn schedule(&self, a_run_loop: &RunLoop, mode: &RunLoopMode) {
        let _ = (a_run_loop, mode);
        match self.absent {}
    }

    /// `Foundation.NSURLConnection.unschedule(from:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unschedule(from:forMode:)"))]
    pub fn unschedule(&self, a_run_loop: &RunLoop, mode: &RunLoopMode) {
        let _ = (a_run_loop, mode);
        match self.absent {}
    }

    /// `Foundation.NSURLConnection.setDelegateQueue(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setDelegateQueue(_:)"))]
    pub fn set_delegate_queue(&self, queue: Option<&OperationQueue>) {
        let _ = queue;
        match self.absent {}
    }

    /// `Foundation.NSURLConnection.canHandle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "canHandle(_:)"))]
    pub fn can_handle(platform: Platform, request: &UrlRequest) -> bool {
        let _ = request;
        platform.never()
    }

    /// `Foundation.NSURLConnection.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsurlConnection {
        platform.never()
    }
}

/// `Foundation.NSURLDownload`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSURLDownload", available = "macOS 15.0")
)]
pub struct NsurlDownload {
    pub(crate) absent: Absent,
}

impl Clone for NsurlDownload {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsurlDownload {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSURLDownload`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsurlDownload> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsurlDownload) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsurlDownload {
    /// `Foundation.NSURLDownload.canResumeDownloadDecoded(withEncodingMIMEType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "canResumeDownloadDecoded(withEncodingMIMEType:)",
            available = "macOS 15.0"
        )
    )]
    pub fn can_resume_download_decoded(platform: Platform, mime_type: &str) -> bool {
        let _ = mime_type;
        platform.never()
    }

    /// `Foundation.NSURLDownload.cancel()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "cancel()", available = "macOS 15.0")
    )]
    pub fn cancel(&self) {
        match self.absent {}
    }

    /// `Foundation.NSURLDownload.setDestination(_:allowOverwrite:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setDestination(_:allowOverwrite:)",
            available = "macOS 15.0"
        )
    )]
    pub fn set_destination(&self, path: &str, allow_overwrite: bool) {
        let _ = (path, allow_overwrite);
        match self.absent {}
    }

    /// `Foundation.NSURLDownload.request`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "request", available = "macOS 15.0")
    )]
    pub fn request(&self) -> UrlRequest {
        match self.absent {}
    }

    /// `Foundation.NSURLDownload.resumeData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "resumeData", available = "macOS 15.0")
    )]
    pub fn resume_data(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `Foundation.NSURLDownload.deletesFileUponFailure`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "deletesFileUponFailure", available = "macOS 15.0")
    )]
    pub fn deletes_file_upon_failure(&self) -> bool {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLDownload.deletesFileUponFailure`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "deletesFileUponFailure", set, available = "macOS 15.0")
    )]
    pub fn set_deletes_file_upon_failure(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLDownload.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0")
    )]
    pub fn new(platform: Platform) -> NsurlDownload {
        platform.never()
    }
}

/// `Foundation.NSURLHandle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSURLHandle",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsurlHandle {
    pub(crate) absent: Absent,
}

impl Clone for NsurlHandle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsurlHandle {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSURLHandle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsurlHandle> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsurlHandle) -> bool {
        let _ = other;
        match self.absent {}
    }
}
