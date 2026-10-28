// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiFindSessionSearchResultDisplayStyle {
    /// `UIKit.UIFindSession.SearchResultDisplayStyle.currentAndTotal`.
    pub const CURRENT_AND_TOTAL: UiFindSessionSearchResultDisplayStyle =
        UiFindSessionSearchResultDisplayStyle(0);

    /// `UIKit.UIFindSession.SearchResultDisplayStyle.total`.
    pub const TOTAL: UiFindSessionSearchResultDisplayStyle =
        UiFindSessionSearchResultDisplayStyle(1);

    /// `UIKit.UIFindSession.SearchResultDisplayStyle.none`.
    pub const NONE: UiFindSessionSearchResultDisplayStyle =
        UiFindSessionSearchResultDisplayStyle(2);
}

/// `UIKit.UIFloatRange`.
#[cfg_attr(rydshift, rydshift_tool::apple(record = "UIKit.UIFloatRange"))]
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct UiFloatRange {
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "minimum"))]
    pub minimum: f64,
    #[cfg_attr(rydshift, rydshift_tool::apple(member = "maximum"))]
    pub maximum: f64,
}

impl UiFloatRange {
    /// `UIKit.UIFloatRange.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiFloatRange {
        platform.never()
    }

    /// `UIKit.UIFloatRange.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> UiFloatRange {
        platform.never()
    }

    /// `UIKit.UIFloatRange.infinite`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "infinite"))]
    pub fn infinite(platform: Platform) -> UiFloatRange {
        platform.never()
    }

    /// `UIKit.UIFloatRange.isInfinite`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isInfinite"))]
    pub fn is_infinite(&self, platform: Platform) -> bool {
        platform.never()
    }
}

/// `any UIKit.UIFocusAnimationContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIFocusAnimationContext", main_actor)
)]
pub struct AnyUiFocusAnimationContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiFocusAnimationContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiFocusAnimationContext {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiFocusAnimationContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UIFocusAnimationCoordinator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFocusAnimationCoordinator", main_actor)
)]
pub struct UiFocusAnimationCoordinator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFocusAnimationCoordinator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFocusAnimationCoordinator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusAnimationCoordinator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusAnimationCoordinator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusAnimationCoordinator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiFocusAnimationCoordinator {
    /// `UIKit.UIFocusAnimationCoordinator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiFocusAnimationCoordinator {
        main.never()
    }
}

/// `UIKit.UIFocusDebugger`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIFocusDebugger", main_actor)
)]
pub struct UiFocusDebugger {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiFocusDebugger {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiFocusDebugger {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIFocusDebugger`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiFocusDebugger> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiFocusDebugger) -> bool {
        let _ = other;
        match self.absent {}
    }
}
