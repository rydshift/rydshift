// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPress {
    /// `UIKit.UIPress.timestamp`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "timestamp"))]
    pub fn timestamp(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIPress.phase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "phase"))]
    pub fn phase(&self) -> UiPressPhase {
        match self.absent {}
    }

    /// `UIKit.UIPress.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> UiPressPressType {
        match self.absent {}
    }

    /// `UIKit.UIPress.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "window"))]
    pub fn window(&self) -> Option<UiWindow> {
        match self.absent {}
    }

    /// `UIKit.UIPress.responder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "responder"))]
    pub fn responder(&self) -> Option<UiResponder> {
        match self.absent {}
    }

    /// `UIKit.UIPress.gestureRecognizers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gestureRecognizers"))]
    pub fn gesture_recognizers(&self) -> Option<Vec<UiGestureRecognizer>> {
        match self.absent {}
    }

    /// `UIKit.UIPress.force`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "force"))]
    pub fn force(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIPress.key`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "key"))]
    pub fn key(&self) -> Option<UiKey> {
        match self.absent {}
    }

    /// `UIKit.UIPress.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiPress {
        platform.never()
    }
}

/// `UIKit.UIPress.Phase`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIPress.Phase"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPressPhase(pub isize);

impl UiPressPhase {
    /// `UIKit.UIPress.Phase.began`.
    pub const BEGAN: UiPressPhase = UiPressPhase(0);

    /// `UIKit.UIPress.Phase.changed`.
    pub const CHANGED: UiPressPhase = UiPressPhase(1);

    /// `UIKit.UIPress.Phase.stationary`.
    pub const STATIONARY: UiPressPhase = UiPressPhase(2);

    /// `UIKit.UIPress.Phase.ended`.
    pub const ENDED: UiPressPhase = UiPressPhase(3);

    /// `UIKit.UIPress.Phase.cancelled`.
    pub const CANCELLED: UiPressPhase = UiPressPhase(4);
}

/// `UIKit.UIPress.PressType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIPress.PressType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPressPressType(pub isize);

impl UiPressPressType {
    /// `UIKit.UIPress.PressType.upArrow`.
    pub const UP_ARROW: UiPressPressType = UiPressPressType(0);

    /// `UIKit.UIPress.PressType.downArrow`.
    pub const DOWN_ARROW: UiPressPressType = UiPressPressType(1);

    /// `UIKit.UIPress.PressType.leftArrow`.
    pub const LEFT_ARROW: UiPressPressType = UiPressPressType(2);

    /// `UIKit.UIPress.PressType.rightArrow`.
    pub const RIGHT_ARROW: UiPressPressType = UiPressPressType(3);

    /// `UIKit.UIPress.PressType.select`.
    pub const SELECT: UiPressPressType = UiPressPressType(4);

    /// `UIKit.UIPress.PressType.menu`.
    pub const MENU: UiPressPressType = UiPressPressType(5);

    /// `UIKit.UIPress.PressType.playPause`.
    pub const PLAY_PAUSE: UiPressPressType = UiPressPressType(6);
}

/// `UIKit.UIPressesEvent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPressesEvent", main_actor)
)]
pub struct UiPressesEvent {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPressesEvent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPressesEvent {
    /// The value as a `UIKit.UIEvent`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_event(&self) -> UiEvent {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPressesEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPressesEvent> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPressesEvent) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPressesEvent {
    /// `UIKit.UIPressesEvent.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPressesEvent {
        main.never()
    }
}

/// `any UIKit.UIPreviewActionItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPreviewActionItem", main_actor)
)]
pub struct AnyUiPreviewActionItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPreviewActionItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPreviewActionItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPreviewActionItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
