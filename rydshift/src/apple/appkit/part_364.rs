// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyNsSeguePerforming {
    /// An object that conforms to `AppKit.NSSeguePerforming` by `value`'s impl of `NsSeguePerforming`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsSeguePerforming>(main: MainThread, value: T) -> AnyNsSeguePerforming {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSSeguePerforming`, which a type conforms to through an adapter: `AnyNsSeguePerforming::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSSeguePerforming"))]
pub trait NsSeguePerforming: Sized + 'static {}

/// `AppKit.NSSelectionAffinity`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSSelectionAffinity"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSelectionAffinity(pub usize);

impl NsSelectionAffinity {
    /// `AppKit.NSSelectionAffinity.upstream`.
    pub const UPSTREAM: NsSelectionAffinity = NsSelectionAffinity(0);

    /// `AppKit.NSSelectionAffinity.downstream`.
    pub const DOWNSTREAM: NsSelectionAffinity = NsSelectionAffinity(1);
}

/// `AppKit.NSSelectionGranularity`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSSelectionGranularity"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSelectionGranularity(pub usize);

impl NsSelectionGranularity {
    /// `AppKit.NSSelectionGranularity.selectByCharacter`.
    pub const SELECT_BY_CHARACTER: NsSelectionGranularity = NsSelectionGranularity(0);

    /// `AppKit.NSSelectionGranularity.selectByWord`.
    pub const SELECT_BY_WORD: NsSelectionGranularity = NsSelectionGranularity(1);

    /// `AppKit.NSSelectionGranularity.selectByParagraph`.
    pub const SELECT_BY_PARAGRAPH: NsSelectionGranularity = NsSelectionGranularity(2);
}

/// `any AppKit.NSServicesMenuRequestor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSServicesMenuRequestor")
)]
pub struct AnyNsServicesMenuRequestor {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsServicesMenuRequestor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsServicesMenuRequestor {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsServicesMenuRequestor) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsServicesMenuRequestor {
    /// An object that conforms to `AppKit.NSServicesMenuRequestor` by `value`'s impl of `NsServicesMenuRequestor`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsServicesMenuRequestor>(
        main: MainThread,
        value: T,
    ) -> AnyNsServicesMenuRequestor {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSServicesMenuRequestor`, which a type conforms to through an adapter: `AnyNsServicesMenuRequestor::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSServicesMenuRequestor")
)]
pub trait NsServicesMenuRequestor: Sized + 'static {}

/// `AppKit.NSShadow`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSShadow"))]
pub struct NsShadow {
    pub(crate) absent: Absent,
}

impl Clone for NsShadow {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsShadow {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSShadow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsShadow> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsShadow) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsShadow {
    /// `AppKit.NSShadow.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsShadow {
        platform.never()
    }

    /// `AppKit.NSShadow.shadowOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowOffset"))]
    pub fn shadow_offset(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSShadow.shadowOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowOffset", set))]
    pub fn set_shadow_offset(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSShadow.shadowBlurRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowBlurRadius"))]
    pub fn shadow_blur_radius(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSShadow.shadowBlurRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowBlurRadius", set))]
    pub fn set_shadow_blur_radius(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSShadow.shadowColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowColor"))]
    pub fn shadow_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSShadow.shadowColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowColor", set))]
    pub fn set_shadow_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSShadow.set()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set()"))]
    pub fn set(&self) {
        match self.absent {}
    }

    /// `AppKit.NSShadow.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsShadow> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSShadow.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl NsShadow {
    /// `AppKit.NSShadow.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSSharingCollaborationMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSSharingCollaborationMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSharingCollaborationMode(pub isize);
