// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any Foundation.NSURLConnectionDataDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSURLConnectionDataDelegate")
)]
pub struct AnyNsurlConnectionDataDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsurlConnectionDataDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsurlConnectionDataDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsurlConnectionDataDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsurlConnectionDataDelegate {
    /// An object that conforms to `Foundation.NSURLConnectionDataDelegate` by `value`'s impl of `NsurlConnectionDataDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsurlConnectionDataDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyNsurlConnectionDataDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.NSURLConnectionDataDelegate`, which a type conforms to through an adapter: `AnyNsurlConnectionDataDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "Foundation.NSURLConnectionDataDelegate")
)]
pub trait NsurlConnectionDataDelegate: Sized + 'static {}

/// `any Foundation.NSURLConnectionDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSURLConnectionDelegate")
)]
pub struct AnyNsurlConnectionDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsurlConnectionDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsurlConnectionDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsurlConnectionDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
