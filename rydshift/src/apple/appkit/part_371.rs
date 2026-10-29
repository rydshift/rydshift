// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSegmentedControlStyle {
    /// `AppKit.NSSegmentedControl.Style.automatic`.
    pub const AUTOMATIC: NsSegmentedControlStyle = NsSegmentedControlStyle(0);

    /// `AppKit.NSSegmentedControl.Style.rounded`.
    pub const ROUNDED: NsSegmentedControlStyle = NsSegmentedControlStyle(1);

    /// `AppKit.NSSegmentedControl.Style.roundRect`.
    pub const ROUND_RECT: NsSegmentedControlStyle = NsSegmentedControlStyle(3);

    /// `AppKit.NSSegmentedControl.Style.texturedSquare`.
    pub const TEXTURED_SQUARE: NsSegmentedControlStyle = NsSegmentedControlStyle(4);

    /// `AppKit.NSSegmentedControl.Style.smallSquare`.
    pub const SMALL_SQUARE: NsSegmentedControlStyle = NsSegmentedControlStyle(6);

    /// `AppKit.NSSegmentedControl.Style.separated`.
    pub const SEPARATED: NsSegmentedControlStyle = NsSegmentedControlStyle(8);

    /// `AppKit.NSSegmentedControl.Style.texturedRounded`.
    pub const TEXTURED_ROUNDED: NsSegmentedControlStyle = NsSegmentedControlStyle(2);

    /// `AppKit.NSSegmentedControl.Style.capsule`.
    pub const CAPSULE: NsSegmentedControlStyle = NsSegmentedControlStyle(5);
}

/// `AppKit.NSSegmentedControl.SwitchTracking`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSSegmentedControl.SwitchTracking")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsSegmentedControlSwitchTracking(pub usize);

impl NsSegmentedControlSwitchTracking {
    /// `AppKit.NSSegmentedControl.SwitchTracking.selectOne`.
    pub const SELECT_ONE: NsSegmentedControlSwitchTracking = NsSegmentedControlSwitchTracking(0);

    /// `AppKit.NSSegmentedControl.SwitchTracking.selectAny`.
    pub const SELECT_ANY: NsSegmentedControlSwitchTracking = NsSegmentedControlSwitchTracking(1);

    /// `AppKit.NSSegmentedControl.SwitchTracking.momentary`.
    pub const MOMENTARY: NsSegmentedControlSwitchTracking = NsSegmentedControlSwitchTracking(2);

    /// `AppKit.NSSegmentedControl.SwitchTracking.momentaryAccelerator`.
    pub const MOMENTARY_ACCELERATOR: NsSegmentedControlSwitchTracking =
        NsSegmentedControlSwitchTracking(3);
}

/// `any AppKit.NSSeguePerforming`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSSeguePerforming"))]
pub struct AnyNsSeguePerforming {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsSeguePerforming {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsSeguePerforming {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsSeguePerforming) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
