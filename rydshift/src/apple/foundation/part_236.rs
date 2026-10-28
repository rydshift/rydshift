// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsurlComponents {
    /// `Foundation.NSURLComponents.rangeOfPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeOfPath"))]
    pub fn range_of_path(&self) -> NsRange {
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.rangeOfQuery`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeOfQuery"))]
    pub fn range_of_query(&self) -> NsRange {
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.rangeOfFragment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rangeOfFragment"))]
    pub fn range_of_fragment(&self) -> NsRange {
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.queryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "queryItems"))]
    pub fn query_items(&self) -> Option<Vec<UrlQueryItem>> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.queryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "queryItems", set))]
    pub fn set_query_items(&self, value: Option<&[&UrlQueryItem]>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSURLComponents.percentEncodedQueryItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "percentEncodedQueryItems"))]
    pub fn percent_encoded_query_items(&self) -> Option<Vec<UrlQueryItem>> {
        match self.absent {}
    }

    /// Sets `Foundation.NSURLComponents.percentEncodedQueryItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "percentEncodedQueryItems", set)
    )]
    pub fn set_percent_encoded_query_items(&self, value: Option<&[&UrlQueryItem]>) {
        let _ = value;
        match self.absent {}
    }
}

/// `Foundation.NSURLConnection`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSURLConnection"))]
pub struct NsurlConnection {
    pub(crate) absent: Absent,
}

impl Clone for NsurlConnection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsurlConnection {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSURLConnection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsurlConnection> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsurlConnection) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
