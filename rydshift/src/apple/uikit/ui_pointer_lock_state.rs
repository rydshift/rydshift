// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPointerLockState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPointerLockState", main_actor)
)]
pub struct UiPointerLockState {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPointerLockState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPointerLockState {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPointerLockState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPointerLockState> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPointerLockState) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPointerLockState {
    /// `UIKit.UIPointerLockState.isLocked`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLocked"))]
    pub fn is_locked(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIPointerLockState.didChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeNotification")
    )]
    pub fn did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UIPointerLockState.sceneUserInfoKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sceneUserInfoKey"))]
    pub fn scene_user_info_key(main: MainThread) -> String {
        main.never()
    }
}

/// `UIKit.UIPointerRegion`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPointerRegion", main_actor)
)]
pub struct UiPointerRegion {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPointerRegion {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPointerRegion {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPointerRegion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPointerRegion> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPointerRegion) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPointerRegion {
    /// `UIKit.UIPointerRegion.rect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rect"))]
    pub fn rect(&self) -> CgRect {
        match self.absent {}
    }
}

/// `UIKit.UIPointerRegionRequest`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPointerRegionRequest", main_actor)
)]
pub struct UiPointerRegionRequest {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPointerRegionRequest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPointerRegionRequest {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPointerRegionRequest`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPointerRegionRequest> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPointerRegionRequest) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPointerRegionRequest {
    /// `UIKit.UIPointerRegionRequest.location`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "location"))]
    pub fn location(&self) -> CgPoint {
        match self.absent {}
    }

    /// `UIKit.UIPointerRegionRequest.modifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modifiers"))]
    pub fn modifiers(&self) -> UiKeyModifierFlags {
        match self.absent {}
    }

    /// `UIKit.UIPointerRegionRequest.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPointerRegionRequest {
        main.never()
    }
}

/// `UIKit.UIPointerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPointerStyle", main_actor)
)]
pub struct UiPointerStyle {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPointerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPointerStyle {
    /// The value as a `UIKit.UIHoverStyle`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_hover_style(&self) -> UiHoverStyle {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPointerStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPointerStyle> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPointerStyle) -> bool {
        let _ = other;
        match self.absent {}
    }
}
