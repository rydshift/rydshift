// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPress`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIPress"))]
pub struct UiPress {
    pub(crate) absent: Absent,
}

impl Clone for UiPress {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPress {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPress> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPress) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIPress.Phase"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPressPhase {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "began"))]
    Began,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "changed"))]
    Changed,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "stationary"))]
    Stationary,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ended"))]
    Ended,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cancelled"))]
    Cancelled,
}

/// `UIKit.UIPress.PressType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIPress.PressType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPressPressType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "upArrow"))]
    UpArrow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "downArrow"))]
    DownArrow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftArrow"))]
    LeftArrow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightArrow"))]
    RightArrow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "select"))]
    Select,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "menu"))]
    Menu,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "playPause"))]
    PlayPause,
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
