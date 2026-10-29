// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIControl.ContentVerticalAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIControl.ContentVerticalAlignment")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiControlContentVerticalAlignment(pub isize);

impl UiControlContentVerticalAlignment {
    /// `UIKit.UIControl.ContentVerticalAlignment.center`.
    pub const CENTER: UiControlContentVerticalAlignment = UiControlContentVerticalAlignment(0);

    /// `UIKit.UIControl.ContentVerticalAlignment.top`.
    pub const TOP: UiControlContentVerticalAlignment = UiControlContentVerticalAlignment(1);

    /// `UIKit.UIControl.ContentVerticalAlignment.bottom`.
    pub const BOTTOM: UiControlContentVerticalAlignment = UiControlContentVerticalAlignment(2);

    /// `UIKit.UIControl.ContentVerticalAlignment.fill`.
    pub const FILL: UiControlContentVerticalAlignment = UiControlContentVerticalAlignment(3);
}

/// `UIKit.UIControl.Event`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIControl.Event", options))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiControlEvent(pub usize);

impl std::ops::BitOr for UiControlEvent {
    type Output = UiControlEvent;

    fn bitor(self, other: UiControlEvent) -> UiControlEvent {
        UiControlEvent(self.0 | other.0)
    }
}

impl UiControlEvent {
    /// `UIKit.UIControl.Event.touchDown`.
    pub const TOUCH_DOWN: UiControlEvent = UiControlEvent(1);

    /// `UIKit.UIControl.Event.touchDownRepeat`.
    pub const TOUCH_DOWN_REPEAT: UiControlEvent = UiControlEvent(2);

    /// `UIKit.UIControl.Event.touchDragInside`.
    pub const TOUCH_DRAG_INSIDE: UiControlEvent = UiControlEvent(4);

    /// `UIKit.UIControl.Event.touchDragOutside`.
    pub const TOUCH_DRAG_OUTSIDE: UiControlEvent = UiControlEvent(8);

    /// `UIKit.UIControl.Event.touchDragEnter`.
    pub const TOUCH_DRAG_ENTER: UiControlEvent = UiControlEvent(16);

    /// `UIKit.UIControl.Event.touchDragExit`.
    pub const TOUCH_DRAG_EXIT: UiControlEvent = UiControlEvent(32);

    /// `UIKit.UIControl.Event.touchUpInside`.
    pub const TOUCH_UP_INSIDE: UiControlEvent = UiControlEvent(64);

    /// `UIKit.UIControl.Event.touchUpOutside`.
    pub const TOUCH_UP_OUTSIDE: UiControlEvent = UiControlEvent(128);

    /// `UIKit.UIControl.Event.touchCancel`.
    pub const TOUCH_CANCEL: UiControlEvent = UiControlEvent(256);

    /// `UIKit.UIControl.Event.valueChanged`.
    pub const VALUE_CHANGED: UiControlEvent = UiControlEvent(4096);

    /// `UIKit.UIControl.Event.primaryActionTriggered`.
    pub const PRIMARY_ACTION_TRIGGERED: UiControlEvent = UiControlEvent(8192);

    /// `UIKit.UIControl.Event.menuActionTriggered`.
    pub const MENU_ACTION_TRIGGERED: UiControlEvent = UiControlEvent(16384);

    /// `UIKit.UIControl.Event.editingDidBegin`.
    pub const EDITING_DID_BEGIN: UiControlEvent = UiControlEvent(65536);

    /// `UIKit.UIControl.Event.editingChanged`.
    pub const EDITING_CHANGED: UiControlEvent = UiControlEvent(131072);

    /// `UIKit.UIControl.Event.editingDidEnd`.
    pub const EDITING_DID_END: UiControlEvent = UiControlEvent(262144);

    /// `UIKit.UIControl.Event.editingDidEndOnExit`.
    pub const EDITING_DID_END_ON_EXIT: UiControlEvent = UiControlEvent(524288);

    /// `UIKit.UIControl.Event.allTouchEvents`.
    pub const ALL_TOUCH_EVENTS: UiControlEvent = UiControlEvent(4095);

    /// `UIKit.UIControl.Event.allEditingEvents`.
    pub const ALL_EDITING_EVENTS: UiControlEvent = UiControlEvent(983040);

    /// `UIKit.UIControl.Event.applicationReserved`.
    pub const APPLICATION_RESERVED: UiControlEvent = UiControlEvent(251658240);

    /// `UIKit.UIControl.Event.systemReserved`.
    pub const SYSTEM_RESERVED: UiControlEvent = UiControlEvent(4026531840);

    /// `UIKit.UIControl.Event.allEvents`.
    pub const ALL_EVENTS: UiControlEvent = UiControlEvent(4294967295);
}

/// `UIKit.UIControl.State`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIControl.State", options))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiControlState(pub usize);

impl std::ops::BitOr for UiControlState {
    type Output = UiControlState;

    fn bitor(self, other: UiControlState) -> UiControlState {
        UiControlState(self.0 | other.0)
    }
}

impl UiControlState {
    /// `UIKit.UIControl.State.normal`.
    pub const NORMAL: UiControlState = UiControlState(0);

    /// `UIKit.UIControl.State.highlighted`.
    pub const HIGHLIGHTED: UiControlState = UiControlState(1);

    /// `UIKit.UIControl.State.disabled`.
    pub const DISABLED: UiControlState = UiControlState(2);

    /// `UIKit.UIControl.State.selected`.
    pub const SELECTED: UiControlState = UiControlState(4);

    /// `UIKit.UIControl.State.focused`.
    pub const FOCUSED: UiControlState = UiControlState(8);

    /// `UIKit.UIControl.State.application`.
    pub const APPLICATION: UiControlState = UiControlState(16711680);

    /// `UIKit.UIControl.State.reserved`.
    pub const RESERVED: UiControlState = UiControlState(4278190080);
}

/// `UIKit.UICornerCurve`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UICornerCurve"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiCornerCurve(pub isize);

impl UiCornerCurve {
    /// `UIKit.UICornerCurve.automatic`.
    pub const AUTOMATIC: UiCornerCurve = UiCornerCurve(0);

    /// `UIKit.UICornerCurve.circular`.
    pub const CIRCULAR: UiCornerCurve = UiCornerCurve(1);

    /// `UIKit.UICornerCurve.continuous`.
    pub const CONTINUOUS: UiCornerCurve = UiCornerCurve(2);
}

/// `UIKit.UICubicTimingParameters`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UICubicTimingParameters", main_actor)
)]
pub struct UiCubicTimingParameters {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiCubicTimingParameters {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiCubicTimingParameters {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UICubicTimingParameters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiCubicTimingParameters> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiCubicTimingParameters) -> bool {
        let _ = other;
        match self.absent {}
    }
}
