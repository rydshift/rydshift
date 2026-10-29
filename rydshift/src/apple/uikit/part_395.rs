// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewCell {
    /// `UIKit.UITableViewCell.multipleSelectionBackgroundView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "multipleSelectionBackgroundView")
    )]
    pub fn multiple_selection_background_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.multipleSelectionBackgroundView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "multipleSelectionBackgroundView", set)
    )]
    pub fn set_multiple_selection_background_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.reuseIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reuseIdentifier"))]
    pub fn reuse_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.prepareForReuse()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareForReuse()"))]
    pub fn prepare_for_reuse(&self) {
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.selectionStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionStyle"))]
    pub fn selection_style(&self) -> UiTableViewCellSelectionStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.selectionStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionStyle", set))]
    pub fn set_selection_style(&self, value: UiTableViewCellSelectionStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected"))]
    pub fn is_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected", set))]
    pub fn set_is_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted"))]
    pub fn is_highlighted(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted", set))]
    pub fn set_is_highlighted(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiTableViewCell {
    /// `UIKit.UITableViewCell.setSelected(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setSelected(_:animated:)"))]
    pub fn set_selected(&self, selected: bool, animated: bool) {
        let _ = (selected, animated);
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.setHighlighted(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setHighlighted(_:animated:)"))]
    pub fn set_highlighted(&self, highlighted: bool, animated: bool) {
        let _ = (highlighted, animated);
        match self.absent {}
    }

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
}

impl UiTableViewCell {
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
}
