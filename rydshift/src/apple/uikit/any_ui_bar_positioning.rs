// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIBarPositioning`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIBarPositioning", main_actor)
)]
pub struct AnyUiBarPositioning {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiBarPositioning {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiBarPositioning {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiBarPositioning) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UIBarPositioningDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIBarPositioningDelegate", main_actor)
)]
pub struct AnyUiBarPositioningDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiBarPositioningDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiBarPositioningDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiBarPositioningDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiBarPositioningDelegate {
    /// An object that conforms to `UIKit.UIBarPositioningDelegate` by `value`'s impl of `UiBarPositioningDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiBarPositioningDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiBarPositioningDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIBarPositioningDelegate`, which a type conforms to through an adapter: `AnyUiBarPositioningDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIBarPositioningDelegate")
)]
pub trait UiBarPositioningDelegate: Sized + 'static {
    /// `UIKit.UIBarPositioningDelegate.position(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "position(for:)"))]
    fn position(&self, main: MainThread, bar: AnyUiBarPositioning) -> UiBarPosition {
        let _ = bar;
        main.never()
    }
}

/// `UIKit.UIBarStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIBarStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiBarStyle(pub isize);

impl UiBarStyle {
    /// `UIKit.UIBarStyle.default`.
    pub const DEFAULT: UiBarStyle = UiBarStyle(0);

    /// `UIKit.UIBarStyle.black`.
    pub const BLACK: UiBarStyle = UiBarStyle(1);
}

/// `UIKit.UIBaselineAdjustment`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIBaselineAdjustment"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiBaselineAdjustment(pub isize);

impl UiBaselineAdjustment {
    /// `UIKit.UIBaselineAdjustment.alignBaselines`.
    pub const ALIGN_BASELINES: UiBaselineAdjustment = UiBaselineAdjustment(0);

    /// `UIKit.UIBaselineAdjustment.alignCenters`.
    pub const ALIGN_CENTERS: UiBaselineAdjustment = UiBaselineAdjustment(1);

    /// `UIKit.UIBaselineAdjustment.none`.
    pub const NONE: UiBaselineAdjustment = UiBaselineAdjustment(2);
}

/// `UIKit.UIBehavioralStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIBehavioralStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiBehavioralStyle(pub usize);

impl UiBehavioralStyle {
    /// `UIKit.UIBehavioralStyle.automatic`.
    pub const AUTOMATIC: UiBehavioralStyle = UiBehavioralStyle(0);

    /// `UIKit.UIBehavioralStyle.pad`.
    pub const PAD: UiBehavioralStyle = UiBehavioralStyle(1);

    /// `UIKit.UIBehavioralStyle.mac`.
    pub const MAC: UiBehavioralStyle = UiBehavioralStyle(2);
}

/// `UIKit.UIBezierPath`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIBezierPath"))]
pub struct UiBezierPath {
    pub(crate) absent: Absent,
}

impl Clone for UiBezierPath {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiBezierPath {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIBezierPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiBezierPath> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiBezierPath) -> bool {
        let _ = other;
        match self.absent {}
    }
}
