// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIControl.ContentVerticalAlignment`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIControl.ContentVerticalAlignment")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiControlContentVerticalAlignment {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fill"))]
    Fill,
}

/// `UIKit.UIControl.Event`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIControl.Event"))]
pub struct UiControlEvent {
    pub(crate) absent: Absent,
}

impl Clone for UiControlEvent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiControlEvent {
    /// `UIKit.UIControl.Event.touchDown`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchDown", main_actor)
    )]
    pub fn touch_down(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.touchDownRepeat`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchDownRepeat", main_actor)
    )]
    pub fn touch_down_repeat(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.touchDragInside`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchDragInside", main_actor)
    )]
    pub fn touch_drag_inside(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.touchDragOutside`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchDragOutside", main_actor)
    )]
    pub fn touch_drag_outside(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.touchDragEnter`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchDragEnter", main_actor)
    )]
    pub fn touch_drag_enter(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.touchDragExit`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchDragExit", main_actor)
    )]
    pub fn touch_drag_exit(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.touchUpInside`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchUpInside", main_actor)
    )]
    pub fn touch_up_inside(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.touchUpOutside`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchUpOutside", main_actor)
    )]
    pub fn touch_up_outside(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.touchCancel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "touchCancel", main_actor)
    )]
    pub fn touch_cancel(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.valueChanged`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "valueChanged", main_actor)
    )]
    pub fn value_changed(main: MainThread) -> UiControlEvent {
        main.never()
    }
}

impl UiControlEvent {
    /// `UIKit.UIControl.Event.primaryActionTriggered`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "primaryActionTriggered", main_actor)
    )]
    pub fn primary_action_triggered(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.menuActionTriggered`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "menuActionTriggered", main_actor)
    )]
    pub fn menu_action_triggered(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.editingDidBegin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "editingDidBegin", main_actor)
    )]
    pub fn editing_did_begin(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.editingChanged`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "editingChanged", main_actor)
    )]
    pub fn editing_changed(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.editingDidEnd`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "editingDidEnd", main_actor)
    )]
    pub fn editing_did_end(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.editingDidEndOnExit`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "editingDidEndOnExit", main_actor)
    )]
    pub fn editing_did_end_on_exit(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.allTouchEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allTouchEvents", main_actor)
    )]
    pub fn all_touch_events(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.allEditingEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allEditingEvents", main_actor)
    )]
    pub fn all_editing_events(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.applicationReserved`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationReserved", main_actor)
    )]
    pub fn application_reserved(main: MainThread) -> UiControlEvent {
        main.never()
    }

    /// `UIKit.UIControl.Event.systemReserved`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "systemReserved", main_actor)
    )]
    pub fn system_reserved(main: MainThread) -> UiControlEvent {
        main.never()
    }
}

impl UiControlEvent {
    /// `UIKit.UIControl.Event.allEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allEvents", main_actor)
    )]
    pub fn all_events(main: MainThread) -> UiControlEvent {
        main.never()
    }
}

/// `UIKit.UIControl.State`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIControl.State"))]
pub struct UiControlState {
    pub(crate) absent: Absent,
}

impl Clone for UiControlState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
