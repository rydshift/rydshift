// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewCell {
    /// Sets `UIKit.UITableViewCell.isEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditing", set))]
    pub fn set_is_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.setEditing(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setEditing(_:animated:)"))]
    pub fn set_editing(&self, editing: bool, animated: bool) {
        let _ = (editing, animated);
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.showingDeleteConfirmation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showingDeleteConfirmation"))]
    pub fn showing_delete_confirmation(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.focusStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusStyle"))]
    pub fn focus_style(&self) -> UiTableViewCellFocusStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.focusStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusStyle", set))]
    pub fn set_focus_style(&self, value: UiTableViewCellFocusStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.willTransition(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willTransition(to:)"))]
    pub fn will_transition(&self, state: UiTableViewCellStateMask) {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.didTransition(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didTransition(to:)"))]
    pub fn did_transition(&self, state: UiTableViewCellStateMask) {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.dragStateDidChange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dragStateDidChange(_:)"))]
    pub fn drag_state_did_change(&self, drag_state: UiTableViewCellDragState) {
        let _ = drag_state;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.userInteractionEnabledWhileDragging`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInteractionEnabledWhileDragging")
    )]
    pub fn user_interaction_enabled_while_dragging(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.userInteractionEnabledWhileDragging`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInteractionEnabledWhileDragging", set)
    )]
    pub fn set_user_interaction_enabled_while_dragging(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiTableViewCell {
    /// `UIKit.UITableViewCell.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiTableViewCell {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UITableViewCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTableViewCell {
        main.never()
    }

    /// `UIKit.UITableViewCell.gestureRecognizer(_:shouldRecognizeSimultaneouslyWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "gestureRecognizer(_:shouldRecognizeSimultaneouslyWith:)")
    )]
    pub fn gesture_recognizer_should_recognize_simultaneously_with(
        &self,
        gesture_recognizer: &UiGestureRecognizer,
        other_gesture_recognizer: &UiGestureRecognizer,
    ) -> bool {
        let _ = (gesture_recognizer, other_gesture_recognizer);
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.gestureRecognizer(_:shouldRequireFailureOf:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "gestureRecognizer(_:shouldRequireFailureOf:)")
    )]
    pub fn gesture_recognizer_should_require_failure_of(
        &self,
        gesture_recognizer: &UiGestureRecognizer,
        other_gesture_recognizer: &UiGestureRecognizer,
    ) -> bool {
        let _ = (gesture_recognizer, other_gesture_recognizer);
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.gestureRecognizer(_:shouldBeRequiredToFailBy:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "gestureRecognizer(_:shouldBeRequiredToFailBy:)")
    )]
    pub fn gesture_recognizer_should_be_required_to_fail_by(
        &self,
        gesture_recognizer: &UiGestureRecognizer,
        other_gesture_recognizer: &UiGestureRecognizer,
    ) -> bool {
        let _ = (gesture_recognizer, other_gesture_recognizer);
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.gestureRecognizer(_:shouldReceive:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "gestureRecognizer(_:shouldReceive:)")
    )]
    pub fn gesture_recognizer_should_receive(
        &self,
        gesture_recognizer: &UiGestureRecognizer,
        touch: &UiTouch,
    ) -> bool {
        let _ = (gesture_recognizer, touch);
        match self.absent {}
    }
}

/// `UIKit.UITableViewCell.AccessoryType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewCell.AccessoryType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewCellAccessoryType(pub isize);

impl UiTableViewCellAccessoryType {
    /// `UIKit.UITableViewCell.AccessoryType.none`.
    pub const NONE: UiTableViewCellAccessoryType = UiTableViewCellAccessoryType(0);

    /// `UIKit.UITableViewCell.AccessoryType.disclosureIndicator`.
    pub const DISCLOSURE_INDICATOR: UiTableViewCellAccessoryType = UiTableViewCellAccessoryType(1);

    /// `UIKit.UITableViewCell.AccessoryType.detailDisclosureButton`.
    pub const DETAIL_DISCLOSURE_BUTTON: UiTableViewCellAccessoryType =
        UiTableViewCellAccessoryType(2);

    /// `UIKit.UITableViewCell.AccessoryType.checkmark`.
    pub const CHECKMARK: UiTableViewCellAccessoryType = UiTableViewCellAccessoryType(3);

    /// `UIKit.UITableViewCell.AccessoryType.detailButton`.
    pub const DETAIL_BUTTON: UiTableViewCellAccessoryType = UiTableViewCellAccessoryType(4);
}

/// `UIKit.UITableViewCell.CellStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewCell.CellStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewCellCellStyle(pub isize);

impl UiTableViewCellCellStyle {
    /// `UIKit.UITableViewCell.CellStyle.default`.
    pub const DEFAULT: UiTableViewCellCellStyle = UiTableViewCellCellStyle(0);

    /// `UIKit.UITableViewCell.CellStyle.value1`.
    pub const VALUE_1: UiTableViewCellCellStyle = UiTableViewCellCellStyle(1);

    /// `UIKit.UITableViewCell.CellStyle.value2`.
    pub const VALUE_2: UiTableViewCellCellStyle = UiTableViewCellCellStyle(2);

    /// `UIKit.UITableViewCell.CellStyle.subtitle`.
    pub const SUBTITLE: UiTableViewCellCellStyle = UiTableViewCellCellStyle(3);
}

/// `UIKit.UITableViewCell.DragState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewCell.DragState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewCellDragState(pub isize);

impl UiTableViewCellDragState {
    /// `UIKit.UITableViewCell.DragState.none`.
    pub const NONE: UiTableViewCellDragState = UiTableViewCellDragState(0);

    /// `UIKit.UITableViewCell.DragState.lifting`.
    pub const LIFTING: UiTableViewCellDragState = UiTableViewCellDragState(1);

    /// `UIKit.UITableViewCell.DragState.dragging`.
    pub const DRAGGING: UiTableViewCellDragState = UiTableViewCellDragState(2);
}

/// `UIKit.UITableViewCell.EditingStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewCell.EditingStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewCellEditingStyle(pub isize);

impl UiTableViewCellEditingStyle {
    /// `UIKit.UITableViewCell.EditingStyle.none`.
    pub const NONE: UiTableViewCellEditingStyle = UiTableViewCellEditingStyle(0);

    /// `UIKit.UITableViewCell.EditingStyle.delete`.
    pub const DELETE: UiTableViewCellEditingStyle = UiTableViewCellEditingStyle(1);

    /// `UIKit.UITableViewCell.EditingStyle.insert`.
    pub const INSERT: UiTableViewCellEditingStyle = UiTableViewCellEditingStyle(2);
}
