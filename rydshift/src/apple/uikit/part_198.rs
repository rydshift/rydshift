// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFocusGuide {
    /// `UIKit.UIFocusGuide.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIFocusGuide.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFocusGuide.preferredFocusEnvironments`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredFocusEnvironments")
    )]
    pub fn preferred_focus_environments(&self) -> Option<Vec<AnyUiFocusEnvironment>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIFocusGuide.preferredFocusEnvironments`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredFocusEnvironments", set)
    )]
    pub fn set_preferred_focus_environments(&self, value: Option<&[&AnyUiFocusEnvironment]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIFocusGuide.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiFocusGuide> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIFocusGuide.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFocusGuide {
        main.never()
    }
}

/// `UIKit.UIFocusHaloEffect`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIFocusHaloEffect"))]
pub struct UiFocusHaloEffect {
    pub(crate) absent: Absent,
}

impl Clone for UiFocusHaloEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiFocusHaloEffect {
    /// The value as a `UIKit.UIFocusEffect`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_focus_effect(&self) -> UiFocusEffect {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusHaloEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusHaloEffect> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusHaloEffect) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
