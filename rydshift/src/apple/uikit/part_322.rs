// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    rydshift_tool::apple(cases = "UIKit.UITableViewCell.AccessoryType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewCellAccessoryType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "disclosureIndicator"))]
    DisclosureIndicator,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "detailDisclosureButton"))]
    DetailDisclosureButton,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "checkmark"))]
    Checkmark,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "detailButton"))]
    DetailButton,
}

/// `UIKit.UITableViewCell.CellStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITableViewCell.CellStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewCellCellStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "value1"))]
    Value1,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "value2"))]
    Value2,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "subtitle"))]
    Subtitle,
}

/// `UIKit.UITableViewCell.DragState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITableViewCell.DragState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewCellDragState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "lifting"))]
    Lifting,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dragging"))]
    Dragging,
}

/// `UIKit.UITableViewCell.EditingStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITableViewCell.EditingStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewCellEditingStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "delete"))]
    Delete,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "insert"))]
    Insert,
}

/// `UIKit.UITableViewCell.FocusStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITableViewCell.FocusStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewCellFocusStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "custom"))]
    Custom,
}

/// `UIKit.UITableViewCell.SelectionStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITableViewCell.SelectionStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewCellSelectionStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "blue"))]
    Blue,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "gray"))]
    Gray,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
}

/// `UIKit.UITableViewCell.SeparatorStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITableViewCell.SeparatorStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTableViewCellSeparatorStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "singleLine"))]
    SingleLine,
}

/// `UIKit.UITableViewCell.StateMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITableViewCell.StateMask")
)]
pub struct UiTableViewCellStateMask {
    pub(crate) absent: Absent,
}

impl Clone for UiTableViewCellStateMask {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTableViewCellStateMask {
    /// `UIKit.UITableViewCell.StateMask.showingEditControl`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showingEditControl", main_actor)
    )]
    pub fn showing_edit_control(main: MainThread) -> UiTableViewCellStateMask {
        main.never()
    }

    /// `UIKit.UITableViewCell.StateMask.showingDeleteConfirmation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showingDeleteConfirmation", main_actor)
    )]
    pub fn showing_delete_confirmation(main: MainThread) -> UiTableViewCellStateMask {
        main.never()
    }
}

/// `UIKit.UITableViewContentHuggingElements`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UITableViewContentHuggingElements")
)]
pub struct UiTableViewContentHuggingElements {
    pub(crate) absent: Absent,
}

impl Clone for UiTableViewContentHuggingElements {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
