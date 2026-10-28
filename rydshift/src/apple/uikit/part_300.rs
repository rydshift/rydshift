// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewCell {
    /// Sets `UIKit.UITableViewCell.automaticallyUpdatesContentConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesContentConfiguration", set)
    )]
    pub fn set_automatically_updates_content_configuration(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView"))]
    pub fn content_view(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.automaticallyUpdatesBackgroundConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesBackgroundConfiguration")
    )]
    pub fn automatically_updates_background_configuration(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.automaticallyUpdatesBackgroundConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyUpdatesBackgroundConfiguration", set)
    )]
    pub fn set_automatically_updates_background_configuration(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView"))]
    pub fn background_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView", set))]
    pub fn set_background_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewCell.selectedBackgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedBackgroundView"))]
    pub fn selected_background_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewCell.selectedBackgroundView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectedBackgroundView", set)
    )]
    pub fn set_selected_background_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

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
}

impl UiTableViewCell {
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
}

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
