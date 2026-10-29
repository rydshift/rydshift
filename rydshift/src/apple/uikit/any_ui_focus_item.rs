// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIFocusItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIFocusItem", main_actor)
)]
pub struct AnyUiFocusItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiFocusItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiFocusItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiFocusItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UIFocusItemContainer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIFocusItemContainer", main_actor)
)]
pub struct AnyUiFocusItemContainer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiFocusItemContainer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiFocusItemContainer {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiFocusItemContainer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIFocusItemDeferralMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIFocusItemDeferralMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiFocusItemDeferralMode(pub isize);

impl UiFocusItemDeferralMode {
    /// `UIKit.UIFocusItemDeferralMode.automatic`.
    pub const AUTOMATIC: UiFocusItemDeferralMode = UiFocusItemDeferralMode(0);

    /// `UIKit.UIFocusItemDeferralMode.always`.
    pub const ALWAYS: UiFocusItemDeferralMode = UiFocusItemDeferralMode(1);

    /// `UIKit.UIFocusItemDeferralMode.never`.
    pub const NEVER: UiFocusItemDeferralMode = UiFocusItemDeferralMode(2);
}

/// `any UIKit.UIFocusItemScrollableContainer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIFocusItemScrollableContainer", main_actor)
)]
pub struct AnyUiFocusItemScrollableContainer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiFocusItemScrollableContainer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiFocusItemScrollableContainer {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiFocusItemScrollableContainer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIFocusMovementHint`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIFocusMovementHint"))]
pub struct UiFocusMovementHint {
    pub(crate) absent: Absent,
}

impl Clone for UiFocusMovementHint {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFocusMovementHint {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusMovementHint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusMovementHint> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusMovementHint) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFocusMovementHint {
    /// `UIKit.UIFocusMovementHint.movementDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "movementDirection"))]
    pub fn movement_direction(&self) -> CgVector {
        match self.absent {}
    }

    /// `UIKit.UIFocusMovementHint.rotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rotation"))]
    pub fn rotation(&self) -> CgVector {
        match self.absent {}
    }

    /// `UIKit.UIFocusMovementHint.translation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "translation"))]
    pub fn translation(&self) -> CgVector {
        match self.absent {}
    }

    /// `UIKit.UIFocusMovementHint.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiFocusMovementHint {
        platform.never()
    }
}

/// `UIKit.UIFocusSoundIdentifier`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIFocusSoundIdentifier")
)]
pub struct UiFocusSoundIdentifier {
    pub(crate) absent: Absent,
}

impl Clone for UiFocusSoundIdentifier {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFocusSoundIdentifier {
    /// `UIKit.UIFocusSoundIdentifier.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UiFocusSoundIdentifier {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIFocusSoundIdentifier.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiFocusSoundIdentifier {
        let _ = raw_value;
        platform.never()
    }
}
