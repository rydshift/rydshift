// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewCell {
    /// `UIKit.UITableViewCell.editingStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editingStyle"))]
    pub fn editing_style(&self) -> UiTableViewCellEditingStyle {
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.showsReorderControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsReorderControl"))]
    pub fn shows_reorder_control(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.showsReorderControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsReorderControl", set))]
    pub fn set_shows_reorder_control(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.shouldIndentWhileEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldIndentWhileEditing"))]
    pub fn should_indent_while_editing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.shouldIndentWhileEditing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldIndentWhileEditing", set)
    )]
    pub fn set_should_indent_while_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.accessoryType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryType"))]
    pub fn accessory_type(&self) -> UiTableViewCellAccessoryType {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.accessoryType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryType", set))]
    pub fn set_accessory_type(&self, value: UiTableViewCellAccessoryType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView"))]
    pub fn accessory_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView", set))]
    pub fn set_accessory_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.editingAccessoryType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editingAccessoryType"))]
    pub fn editing_accessory_type(&self) -> UiTableViewCellAccessoryType {
        match self.absent {}
    }
}

impl UiTableViewCell {
    /// Sets `UIKit.UITableViewCell.editingAccessoryType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editingAccessoryType", set))]
    pub fn set_editing_accessory_type(&self, value: UiTableViewCellAccessoryType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.editingAccessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editingAccessoryView"))]
    pub fn editing_accessory_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.editingAccessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "editingAccessoryView", set))]
    pub fn set_editing_accessory_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.indentationLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indentationLevel"))]
    pub fn indentation_level(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.indentationLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indentationLevel", set))]
    pub fn set_indentation_level(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.indentationWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indentationWidth"))]
    pub fn indentation_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.indentationWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indentationWidth", set))]
    pub fn set_indentation_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.separatorInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatorInset"))]
    pub fn separator_inset(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.separatorInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatorInset", set))]
    pub fn set_separator_inset(&self, value: &UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.isEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditing"))]
    pub fn is_editing(&self) -> bool {
        match self.absent {}
    }
}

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
    pub fn will_transition(&self, state: &UiTableViewCellStateMask) {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.didTransition(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didTransition(to:)"))]
    pub fn did_transition(&self, state: &UiTableViewCellStateMask) {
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
