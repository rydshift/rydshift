// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFocusHaloEffect {
    /// `UIKit.UIFocusHaloEffect.init(rect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rect:)"))]
    pub fn with_rect(platform: Platform, rect: CgRect) -> UiFocusHaloEffect {
        let _ = rect;
        platform.never()
    }

    /// `UIKit.UIFocusHaloEffect.init(path:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(path:)"))]
    pub fn with_path(platform: Platform, bezier_path: &UiBezierPath) -> UiFocusHaloEffect {
        let _ = bezier_path;
        platform.never()
    }

    /// `UIKit.UIFocusHaloEffect.containerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerView"))]
    pub fn container_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIFocusHaloEffect.containerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "containerView", set))]
    pub fn set_container_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFocusHaloEffect.referenceView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "referenceView"))]
    pub fn reference_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIFocusHaloEffect.referenceView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "referenceView", set))]
    pub fn set_reference_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFocusHaloEffect.position`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "position"))]
    pub fn position(&self) -> UiFocusHaloEffectPosition {
        match self.absent {}
    }

    /// Sets `UIKit.UIFocusHaloEffect.position`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "position", set))]
    pub fn set_position(&self, value: UiFocusHaloEffectPosition) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFocusHaloEffect.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiFocusHaloEffect {
        platform.never()
    }
}

/// `UIKit.UIFocusHaloEffect.Position`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIFocusHaloEffect.Position")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiFocusHaloEffectPosition(pub isize);

impl UiFocusHaloEffectPosition {
    /// `UIKit.UIFocusHaloEffect.Position.automatic`.
    pub const AUTOMATIC: UiFocusHaloEffectPosition = UiFocusHaloEffectPosition(0);

    /// `UIKit.UIFocusHaloEffect.Position.outside`.
    pub const OUTSIDE: UiFocusHaloEffectPosition = UiFocusHaloEffectPosition(1);

    /// `UIKit.UIFocusHaloEffect.Position.inside`.
    pub const INSIDE: UiFocusHaloEffectPosition = UiFocusHaloEffectPosition(2);
}

/// `UIKit.UIFocusHeading`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIFocusHeading", options))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiFocusHeading(pub usize);

impl std::ops::BitOr for UiFocusHeading {
    type Output = UiFocusHeading;

    fn bitor(self, other: UiFocusHeading) -> UiFocusHeading {
        UiFocusHeading(self.0 | other.0)
    }
}

impl UiFocusHeading {
    /// `UIKit.UIFocusHeading.up`.
    pub const UP: UiFocusHeading = UiFocusHeading(1);

    /// `UIKit.UIFocusHeading.down`.
    pub const DOWN: UiFocusHeading = UiFocusHeading(2);

    /// `UIKit.UIFocusHeading.left`.
    pub const LEFT: UiFocusHeading = UiFocusHeading(4);

    /// `UIKit.UIFocusHeading.right`.
    pub const RIGHT: UiFocusHeading = UiFocusHeading(8);

    /// `UIKit.UIFocusHeading.next`.
    pub const NEXT: UiFocusHeading = UiFocusHeading(16);

    /// `UIKit.UIFocusHeading.previous`.
    pub const PREVIOUS: UiFocusHeading = UiFocusHeading(32);

    /// `UIKit.UIFocusHeading.first`.
    pub const FIRST: UiFocusHeading = UiFocusHeading(256);

    /// `UIKit.UIFocusHeading.last`.
    pub const LAST: UiFocusHeading = UiFocusHeading(512);
}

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
