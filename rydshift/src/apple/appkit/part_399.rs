// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsStackViewDistribution {
    /// `AppKit.NSStackView.Distribution.gravityAreas`.
    pub const GRAVITY_AREAS: NsStackViewDistribution = NsStackViewDistribution(-1);

    /// `AppKit.NSStackView.Distribution.fill`.
    pub const FILL: NsStackViewDistribution = NsStackViewDistribution(0);

    /// `AppKit.NSStackView.Distribution.fillEqually`.
    pub const FILL_EQUALLY: NsStackViewDistribution = NsStackViewDistribution(1);

    /// `AppKit.NSStackView.Distribution.fillProportionally`.
    pub const FILL_PROPORTIONALLY: NsStackViewDistribution = NsStackViewDistribution(2);

    /// `AppKit.NSStackView.Distribution.equalSpacing`.
    pub const EQUAL_SPACING: NsStackViewDistribution = NsStackViewDistribution(3);

    /// `AppKit.NSStackView.Distribution.equalCentering`.
    pub const EQUAL_CENTERING: NsStackViewDistribution = NsStackViewDistribution(4);
}

/// `AppKit.NSStackView.Gravity`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSStackView.Gravity"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsStackViewGravity(pub isize);

impl NsStackViewGravity {
    /// `AppKit.NSStackView.Gravity.top`.
    pub const TOP: NsStackViewGravity = NsStackViewGravity(1);

    /// `AppKit.NSStackView.Gravity.center`.
    pub const CENTER: NsStackViewGravity = NsStackViewGravity(2);

    /// `AppKit.NSStackView.Gravity.bottom`.
    pub const BOTTOM: NsStackViewGravity = NsStackViewGravity(3);
}

/// `AppKit.NSStackView.VisibilityPriority`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSStackView.VisibilityPriority")
)]
pub struct NsStackViewVisibilityPriority {
    pub(crate) absent: Absent,
}

impl Clone for NsStackViewVisibilityPriority {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsStackViewVisibilityPriority {
    /// `AppKit.NSStackView.VisibilityPriority.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: f32) -> NsStackViewVisibilityPriority {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSStackView.VisibilityPriority.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: f32) -> NsStackViewVisibilityPriority {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSStackView.VisibilityPriority.mustHold`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "mustHold", main_actor)
    )]
    pub fn must_hold(main: MainThread) -> NsStackViewVisibilityPriority {
        main.never()
    }

    /// `AppKit.NSStackView.VisibilityPriority.detachOnlyIfNecessary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "detachOnlyIfNecessary", main_actor)
    )]
    pub fn detach_only_if_necessary(main: MainThread) -> NsStackViewVisibilityPriority {
        main.never()
    }

    /// `AppKit.NSStackView.VisibilityPriority.notVisible`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "notVisible", main_actor)
    )]
    pub fn not_visible(main: MainThread) -> NsStackViewVisibilityPriority {
        main.never()
    }
}

/// `any AppKit.NSStandardKeyBindingResponding`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSStandardKeyBindingResponding", main_actor)
)]
pub struct AnyNsStandardKeyBindingResponding {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyNsStandardKeyBindingResponding {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyNsStandardKeyBindingResponding {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsStandardKeyBindingResponding) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsStandardKeyBindingResponding {
    /// An object that conforms to `AppKit.NSStandardKeyBindingResponding` by `value`'s impl of `NsStandardKeyBindingResponding`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsStandardKeyBindingResponding>(
        main: MainThread,
        value: T,
    ) -> AnyNsStandardKeyBindingResponding {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSStandardKeyBindingResponding`, which a type conforms to through an adapter: `AnyNsStandardKeyBindingResponding::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSStandardKeyBindingResponding")
)]
pub trait NsStandardKeyBindingResponding: Sized + 'static {}

/// `AppKit.NSStatusBar`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSStatusBar"))]
pub struct NsStatusBar {
    pub(crate) absent: Absent,
}

impl Clone for NsStatusBar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsStatusBar {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSStatusBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStatusBar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStatusBar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsStatusBar {
    /// `AppKit.NSStatusBar.system`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "system"))]
    pub fn system(platform: Platform) -> NsStatusBar {
        platform.never()
    }

    /// `AppKit.NSStatusBar.statusItem(withLength:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "statusItem(withLength:)"))]
    pub fn status_item(&self, length: f64) -> NsStatusItem {
        let _ = length;
        match self.absent {}
    }

    /// `AppKit.NSStatusBar.removeStatusItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeStatusItem(_:)"))]
    pub fn remove_status_item(&self, item: &NsStatusItem) {
        let _ = item;
        match self.absent {}
    }

    /// `AppKit.NSStatusBar.isVertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVertical"))]
    pub fn is_vertical(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSStatusBar.thickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "thickness"))]
    pub fn thickness(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSStatusBar.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsStatusBar {
        platform.never()
    }
}
