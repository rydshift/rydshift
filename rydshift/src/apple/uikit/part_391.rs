// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableView {
    /// `UIKit.UITableView.moveSection(_:toSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveSection(_:toSection:)"))]
    pub fn move_section(&self, section: isize, new_section: isize) {
        let _ = (section, new_section);
        match self.absent {}
    }

    /// `UIKit.UITableView.reloadSections(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadSections(_:with:)"))]
    pub fn reload_sections(&self, sections: &IndexSet, animation: UiTableViewRowAnimation) {
        let _ = (sections, animation);
        match self.absent {}
    }

    /// `UIKit.UITableView.insertRows(at:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertRows(at:with:)"))]
    pub fn insert_rows(&self, index_paths: &[&IndexPath], animation: UiTableViewRowAnimation) {
        let _ = (index_paths, animation);
        match self.absent {}
    }

    /// `UIKit.UITableView.deleteRows(at:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteRows(at:with:)"))]
    pub fn delete_rows(&self, index_paths: &[&IndexPath], animation: UiTableViewRowAnimation) {
        let _ = (index_paths, animation);
        match self.absent {}
    }

    /// `UIKit.UITableView.moveRow(at:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveRow(at:to:)"))]
    pub fn move_row(&self, index_path: &IndexPath, new_index_path: &IndexPath) {
        let _ = (index_path, new_index_path);
        match self.absent {}
    }

    /// `UIKit.UITableView.reloadRows(at:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadRows(at:with:)"))]
    pub fn reload_rows(&self, index_paths: &[&IndexPath], animation: UiTableViewRowAnimation) {
        let _ = (index_paths, animation);
        match self.absent {}
    }

    /// `UIKit.UITableView.reconfigureRows(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reconfigureRows(at:)"))]
    pub fn reconfigure_rows(&self, index_paths: &[&IndexPath]) {
        let _ = index_paths;
        match self.absent {}
    }

    /// `UIKit.UITableView.hasUncommittedUpdates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasUncommittedUpdates"))]
    pub fn has_uncommitted_updates(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITableView.reloadData()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadData()"))]
    pub fn reload_data(&self) {
        match self.absent {}
    }

    /// `UIKit.UITableView.reloadSectionIndexTitles()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reloadSectionIndexTitles()"))]
    pub fn reload_section_index_titles(&self) {
        match self.absent {}
    }
}

impl UiTableView {
    /// `UIKit.UITableView.isEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditing"))]
    pub fn is_editing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.isEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditing", set))]
    pub fn set_is_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.setEditing(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setEditing(_:animated:)"))]
    pub fn set_editing(&self, editing: bool, animated: bool) {
        let _ = (editing, animated);
        match self.absent {}
    }

    /// `UIKit.UITableView.allowsSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsSelection"))]
    pub fn allows_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.allowsSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsSelection", set))]
    pub fn set_allows_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.allowsSelectionDuringEditing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsSelectionDuringEditing")
    )]
    pub fn allows_selection_during_editing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.allowsSelectionDuringEditing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsSelectionDuringEditing", set)
    )]
    pub fn set_allows_selection_during_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.allowsMultipleSelection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMultipleSelection"))]
    pub fn allows_multiple_selection(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.allowsMultipleSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsMultipleSelection", set)
    )]
    pub fn set_allows_multiple_selection(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.allowsMultipleSelectionDuringEditing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsMultipleSelectionDuringEditing")
    )]
    pub fn allows_multiple_selection_during_editing(&self) -> bool {
        match self.absent {}
    }
}

impl UiTableView {
    /// Sets `UIKit.UITableView.allowsMultipleSelectionDuringEditing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsMultipleSelectionDuringEditing", set)
    )]
    pub fn set_allows_multiple_selection_during_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.indexPathForSelectedRow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexPathForSelectedRow"))]
    pub fn index_path_for_selected_row(&self) -> Option<IndexPath> {
        match self.absent {}
    }

    /// `UIKit.UITableView.indexPathsForSelectedRows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexPathsForSelectedRows"))]
    pub fn index_paths_for_selected_rows(&self) -> Option<Vec<IndexPath>> {
        match self.absent {}
    }

    /// `UIKit.UITableView.selectRow(at:animated:scrollPosition:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "selectRow(at:animated:scrollPosition:)")
    )]
    pub fn select_row(
        &self,
        index_path: Option<&IndexPath>,
        animated: bool,
        scroll_position: UiTableViewScrollPosition,
    ) {
        let _ = (index_path, animated, scroll_position);
        match self.absent {}
    }

    /// `UIKit.UITableView.deselectRow(at:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deselectRow(at:animated:)"))]
    pub fn deselect_row(&self, index_path: &IndexPath, animated: bool) {
        let _ = (index_path, animated);
        match self.absent {}
    }

    /// `UIKit.UITableView.sectionIndexMinimumDisplayRowCount`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionIndexMinimumDisplayRowCount")
    )]
    pub fn section_index_minimum_display_row_count(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.sectionIndexMinimumDisplayRowCount`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionIndexMinimumDisplayRowCount", set)
    )]
    pub fn set_section_index_minimum_display_row_count(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.sectionIndexColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionIndexColor"))]
    pub fn section_index_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.sectionIndexColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionIndexColor", set))]
    pub fn set_section_index_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.sectionIndexBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionIndexBackgroundColor")
    )]
    pub fn section_index_background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }
}
