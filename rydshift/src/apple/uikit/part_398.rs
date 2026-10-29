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

/// `UIKit.UITableViewCell.FocusStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewCell.FocusStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewCellFocusStyle(pub isize);

impl UiTableViewCellFocusStyle {
    /// `UIKit.UITableViewCell.FocusStyle.default`.
    pub const DEFAULT: UiTableViewCellFocusStyle = UiTableViewCellFocusStyle(0);

    /// `UIKit.UITableViewCell.FocusStyle.custom`.
    pub const CUSTOM: UiTableViewCellFocusStyle = UiTableViewCellFocusStyle(1);
}

/// `UIKit.UITableViewCell.SelectionStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewCell.SelectionStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewCellSelectionStyle(pub isize);

impl UiTableViewCellSelectionStyle {
    /// `UIKit.UITableViewCell.SelectionStyle.none`.
    pub const NONE: UiTableViewCellSelectionStyle = UiTableViewCellSelectionStyle(0);

    /// `UIKit.UITableViewCell.SelectionStyle.blue`.
    pub const BLUE: UiTableViewCellSelectionStyle = UiTableViewCellSelectionStyle(1);

    /// `UIKit.UITableViewCell.SelectionStyle.gray`.
    pub const GRAY: UiTableViewCellSelectionStyle = UiTableViewCellSelectionStyle(2);

    /// `UIKit.UITableViewCell.SelectionStyle.default`.
    pub const DEFAULT: UiTableViewCellSelectionStyle = UiTableViewCellSelectionStyle(3);
}

/// `UIKit.UITableViewCell.SeparatorStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewCell.SeparatorStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewCellSeparatorStyle(pub isize);

impl UiTableViewCellSeparatorStyle {
    /// `UIKit.UITableViewCell.SeparatorStyle.none`.
    pub const NONE: UiTableViewCellSeparatorStyle = UiTableViewCellSeparatorStyle(0);

    /// `UIKit.UITableViewCell.SeparatorStyle.singleLine`.
    pub const SINGLE_LINE: UiTableViewCellSeparatorStyle = UiTableViewCellSeparatorStyle(1);
}

/// `UIKit.UITableViewCell.StateMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITableViewCell.StateMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTableViewCellStateMask(pub usize);

impl std::ops::BitOr for UiTableViewCellStateMask {
    type Output = UiTableViewCellStateMask;

    fn bitor(self, other: UiTableViewCellStateMask) -> UiTableViewCellStateMask {
        UiTableViewCellStateMask(self.0 | other.0)
    }
}

impl UiTableViewCellStateMask {
    /// `UIKit.UITableViewCell.StateMask.showingEditControl`.
    pub const SHOWING_EDIT_CONTROL: UiTableViewCellStateMask = UiTableViewCellStateMask(1);

    /// `UIKit.UITableViewCell.StateMask.showingDeleteConfirmation`.
    pub const SHOWING_DELETE_CONFIRMATION: UiTableViewCellStateMask = UiTableViewCellStateMask(2);
}
