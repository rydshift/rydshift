// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiTableView {
    /// Sets `UIKit.UITableView.sectionIndexBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionIndexBackgroundColor", set)
    )]
    pub fn set_section_index_background_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.sectionIndexTrackingBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionIndexTrackingBackgroundColor")
    )]
    pub fn section_index_tracking_background_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.sectionIndexTrackingBackgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionIndexTrackingBackgroundColor", set)
    )]
    pub fn set_section_index_tracking_background_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.separatorStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatorStyle"))]
    pub fn separator_style(&self) -> UiTableViewCellSeparatorStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.separatorStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatorStyle", set))]
    pub fn set_separator_style(&self, value: UiTableViewCellSeparatorStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.separatorColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatorColor"))]
    pub fn separator_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.separatorColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatorColor", set))]
    pub fn set_separator_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.separatorEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatorEffect"))]
    pub fn separator_effect(&self) -> Option<UiVisualEffect> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.separatorEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatorEffect", set))]
    pub fn set_separator_effect(&self, value: Option<&UiVisualEffect>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.cellLayoutMarginsFollowReadableWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "cellLayoutMarginsFollowReadableWidth")
    )]
    pub fn cell_layout_margins_follow_readable_width(&self) -> bool {
        match self.absent {}
    }
}
