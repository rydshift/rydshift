// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAnimationBlockingMode {
    /// `AppKit.NSAnimation.BlockingMode.blocking`.
    pub const BLOCKING: NsAnimationBlockingMode = NsAnimationBlockingMode(0);

    /// `AppKit.NSAnimation.BlockingMode.nonblocking`.
    pub const NONBLOCKING: NsAnimationBlockingMode = NsAnimationBlockingMode(1);

    /// `AppKit.NSAnimation.BlockingMode.nonblockingThreaded`.
    pub const NONBLOCKING_THREADED: NsAnimationBlockingMode = NsAnimationBlockingMode(2);
}

/// `AppKit.NSAnimationContext`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSAnimationContext"))]
pub struct NsAnimationContext {
    pub(crate) absent: Absent,
}

impl Clone for NsAnimationContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAnimationContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSAnimationContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAnimationContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAnimationContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAnimationContext {
    /// `AppKit.NSAnimationContext.runAnimationGroup(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "runAnimationGroup(_:)", callback = "during")
    )]
    pub fn run_animation_group(platform: Platform, changes: Box<dyn FnMut(NsAnimationContext)>) {
        let _ = changes;
        platform.never()
    }

    /// `AppKit.NSAnimationContext.beginGrouping()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "beginGrouping()"))]
    pub fn begin_grouping(platform: Platform) {
        platform.never()
    }

    /// `AppKit.NSAnimationContext.endGrouping()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "endGrouping()"))]
    pub fn end_grouping(platform: Platform) {
        platform.never()
    }

    /// `AppKit.NSAnimationContext.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> NsAnimationContext {
        platform.never()
    }

    /// `AppKit.NSAnimationContext.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSAnimationContext.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration", set))]
    pub fn set_duration(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAnimationContext.allowsImplicitAnimation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsImplicitAnimation"))]
    pub fn allows_implicit_animation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSAnimationContext.allowsImplicitAnimation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsImplicitAnimation", set)
    )]
    pub fn set_allows_implicit_animation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAnimationContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsAnimationContext {
        platform.never()
    }
}

/// `AppKit.NSAnimation.Curve`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSAnimation.Curve"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsAnimationCurve(pub usize);

impl NsAnimationCurve {
    /// `AppKit.NSAnimation.Curve.easeInOut`.
    pub const EASE_IN_OUT: NsAnimationCurve = NsAnimationCurve(0);

    /// `AppKit.NSAnimation.Curve.easeIn`.
    pub const EASE_IN: NsAnimationCurve = NsAnimationCurve(1);

    /// `AppKit.NSAnimation.Curve.easeOut`.
    pub const EASE_OUT: NsAnimationCurve = NsAnimationCurve(2);

    /// `AppKit.NSAnimation.Curve.linear`.
    pub const LINEAR: NsAnimationCurve = NsAnimationCurve(3);
}

/// `any AppKit.NSAnimationDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAnimationDelegate")
)]
pub struct AnyNsAnimationDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAnimationDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAnimationDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAnimationDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsAnimationDelegate {
    /// An object that conforms to `AppKit.NSAnimationDelegate` by `value`'s impl of `NsAnimationDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsAnimationDelegate>(main: MainThread, value: T) -> AnyNsAnimationDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSAnimationDelegate`, which a type conforms to through an adapter: `AnyNsAnimationDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSAnimationDelegate"))]
pub trait NsAnimationDelegate: Sized + 'static {}

/// `AppKit.NSAppKitVersion`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSAppKitVersion"))]
pub struct NsAppKitVersion {
    pub(crate) absent: Absent,
}

impl Clone for NsAppKitVersion {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
