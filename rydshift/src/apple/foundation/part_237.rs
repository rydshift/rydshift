// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyNsurlConnectionDelegate {
    /// An object that conforms to `Foundation.NSURLConnectionDelegate` by `value`'s impl of `NsurlConnectionDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsurlConnectionDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsurlConnectionDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.NSURLConnectionDelegate`, which a type conforms to through an adapter: `AnyNsurlConnectionDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.NSURLConnectionDelegate")
)]
pub trait NsurlConnectionDelegate: Sized + 'static {}

/// `any Foundation.NSURLConnectionDownloadDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSURLConnectionDownloadDelegate")
)]
pub struct AnyNsurlConnectionDownloadDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsurlConnectionDownloadDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsurlConnectionDownloadDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsurlConnectionDownloadDelegate) -> bool {
        let _ = other;
        match self.absent {}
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

/// `any Foundation.NSURLDownloadDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        protocol = "Foundation.NSURLDownloadDelegate",
        available = "macOS 15.0"
    )
)]
pub struct AnyNsurlDownloadDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsurlDownloadDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsurlDownloadDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsurlDownloadDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsurlDownloadDelegate {
    /// An object that conforms to `Foundation.NSURLDownloadDelegate` by `value`'s impl of `NsurlDownloadDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsurlDownloadDelegate>(main: MainThread, value: T) -> AnyNsurlDownloadDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.NSURLDownloadDelegate`, which a type conforms to through an adapter: `AnyNsurlDownloadDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.NSURLDownloadDelegate")
)]
pub trait NsurlDownloadDelegate: Sized + 'static {}
