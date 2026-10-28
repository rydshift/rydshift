// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFocusHeading {
    /// `UIKit.UIFocusHeading.up`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "up"))]
    pub fn up(platform: Platform) -> UiFocusHeading {
        platform.never()
    }

    /// `UIKit.UIFocusHeading.down`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "down"))]
    pub fn down(platform: Platform) -> UiFocusHeading {
        platform.never()
    }

    /// `UIKit.UIFocusHeading.left`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "left"))]
    pub fn left(platform: Platform) -> UiFocusHeading {
        platform.never()
    }

    /// `UIKit.UIFocusHeading.right`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "right"))]
    pub fn right(platform: Platform) -> UiFocusHeading {
        platform.never()
    }

    /// `UIKit.UIFocusHeading.next`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "next"))]
    pub fn next(platform: Platform) -> UiFocusHeading {
        platform.never()
    }

    /// `UIKit.UIFocusHeading.previous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "previous"))]
    pub fn previous(platform: Platform) -> UiFocusHeading {
        platform.never()
    }

    /// `UIKit.UIFocusHeading.first`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "first"))]
    pub fn first(platform: Platform) -> UiFocusHeading {
        platform.never()
    }

    /// `UIKit.UIFocusHeading.last`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "last"))]
    pub fn last(platform: Platform) -> UiFocusHeading {
        platform.never()
    }
}

/// `UIKit.UIFocusItemDeferralMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIFocusItemDeferralMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiFocusItemDeferralMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "always"))]
    Always,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "never"))]
    Never,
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

/// `UIKit.UIFocusSystem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFocusSystem", main_actor)
)]
pub struct UiFocusSystem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFocusSystem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFocusSystem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusSystem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusSystem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
