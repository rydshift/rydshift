// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsBundleResourceRequest {
    /// `Foundation.NSBundleResourceRequest.loadingPriority`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "loadingPriority",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn loading_priority(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `Foundation.NSBundleResourceRequest.loadingPriority`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "loadingPriority",
            set,
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn set_loading_priority(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.NSBundleResourceRequest.bundle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "bundle", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn bundle(&self) -> Bundle {
        match self.absent {}
    }

    /// `Foundation.NSBundleResourceRequest.conditionallyBeginAccessingResources(completionHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "conditionallyBeginAccessingResources(completionHandler:)",
            available = "iOS 18.0, macCatalyst 18.0",
            callback = "hopped"
        )
    )]
    pub fn conditionally_begin_accessing_resources(
        &self,
        completion_handler: Box<dyn FnMut(bool)>,
    ) {
        let _ = completion_handler;
        match self.absent {}
    }

    /// `Foundation.NSBundleResourceRequest.endAccessingResources()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "endAccessingResources()",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn end_accessing_resources(&self) {
        match self.absent {}
    }

    /// `Foundation.NSBundleResourceRequest.progress`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "progress", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn progress(&self) -> Progress {
        match self.absent {}
    }

    /// `Foundation.NSBundleResourceRequest.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsBundleResourceRequest {
        platform.never()
    }
}

/// `any Foundation.NSCacheDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "Foundation.NSCacheDelegate")
)]
pub struct AnyNsCacheDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsCacheDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsCacheDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsCacheDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsCacheDelegate {
    /// An object that conforms to `Foundation.NSCacheDelegate` by `value`'s impl of `NsCacheDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsCacheDelegate>(main: MainThread, value: T) -> AnyNsCacheDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.NSCacheDelegate`, which a type conforms to through an adapter: `AnyNsCacheDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "Foundation.NSCacheDelegate"))]
pub trait NsCacheDelegate: Sized + 'static {}

/// `Foundation.NSCalendar`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSCalendar"))]
pub struct NsCalendar {
    pub(crate) absent: Absent,
}

impl Clone for NsCalendar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsCalendar {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSCalendar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCalendar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCalendar) -> bool {
        let _ = other;
        match self.absent {}
    }
}
