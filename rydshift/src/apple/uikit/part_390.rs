// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableView {
    /// Sets `UIKit.UITableView.sectionHeaderTopPadding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sectionHeaderTopPadding", set)
    )]
    pub fn set_section_header_top_padding(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.separatorInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatorInset"))]
    pub fn separator_inset(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.separatorInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatorInset", set))]
    pub fn set_separator_inset(&self, value: UiEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.separatorInsetReference`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "separatorInsetReference"))]
    pub fn separator_inset_reference(&self) -> UiTableViewSeparatorInsetReference {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.separatorInsetReference`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "separatorInsetReference", set)
    )]
    pub fn set_separator_inset_reference(&self, value: UiTableViewSeparatorInsetReference) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.selfSizingInvalidation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selfSizingInvalidation"))]
    pub fn self_sizing_invalidation(&self) -> UiTableViewSelfSizingInvalidation {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.selfSizingInvalidation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selfSizingInvalidation", set)
    )]
    pub fn set_self_sizing_invalidation(&self, value: UiTableViewSelfSizingInvalidation) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView"))]
    pub fn background_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.backgroundView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundView", set))]
    pub fn set_background_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.contextMenuInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contextMenuInteraction"))]
    pub fn context_menu_interaction(&self) -> Option<UiContextMenuInteraction> {
        match self.absent {}
    }
}

impl UiTableView {
    /// `UIKit.UITableView.numberOfSections`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfSections"))]
    pub fn number_of_sections(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UITableView.numberOfRows(inSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "numberOfRows(inSection:)"))]
    pub fn number_of_rows(&self, section: isize) -> isize {
        let _ = section;
        match self.absent {}
    }

    /// `UIKit.UITableView.rect(forSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rect(forSection:)"))]
    pub fn rect(&self, section: isize) -> CgRect {
        let _ = section;
        match self.absent {}
    }

    /// `UIKit.UITableView.rectForHeader(inSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rectForHeader(inSection:)"))]
    pub fn rect_for_header(&self, section: isize) -> CgRect {
        let _ = section;
        match self.absent {}
    }

    /// `UIKit.UITableView.rectForFooter(inSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rectForFooter(inSection:)"))]
    pub fn rect_for_footer(&self, section: isize) -> CgRect {
        let _ = section;
        match self.absent {}
    }

    /// `UIKit.UITableView.rectForRow(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rectForRow(at:)"))]
    pub fn rect_for_row(&self, index_path: &IndexPath) -> CgRect {
        let _ = index_path;
        match self.absent {}
    }

    /// `UIKit.UITableView.indexPathForRow(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexPathForRow(at:)"))]
    pub fn index_path_for_row(&self, point: CgPoint) -> Option<IndexPath> {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UITableView.indexPath(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexPath(for:)"))]
    pub fn index_path(&self, cell: &UiTableViewCell) -> Option<IndexPath> {
        let _ = cell;
        match self.absent {}
    }

    /// `UIKit.UITableView.indexPathsForRows(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "indexPathsForRows(in:)"))]
    pub fn index_paths_for_rows(&self, rect: CgRect) -> Option<Vec<IndexPath>> {
        let _ = rect;
        match self.absent {}
    }

    /// `UIKit.UITableView.cellForRow(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cellForRow(at:)"))]
    pub fn cell_for_row(&self, index_path: &IndexPath) -> Option<UiTableViewCell> {
        let _ = index_path;
        match self.absent {}
    }
}

impl UiTableView {
    /// `UIKit.UITableView.visibleCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibleCells"))]
    pub fn visible_cells(&self) -> Vec<UiTableViewCell> {
        match self.absent {}
    }

    /// `UIKit.UITableView.indexPathsForVisibleRows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "indexPathsForVisibleRows"))]
    pub fn index_paths_for_visible_rows(&self) -> Option<Vec<IndexPath>> {
        match self.absent {}
    }

    /// `UIKit.UITableView.headerView(forSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "headerView(forSection:)"))]
    pub fn header_view(&self, section: isize) -> Option<UiTableViewHeaderFooterView> {
        let _ = section;
        match self.absent {}
    }

    /// `UIKit.UITableView.footerView(forSection:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "footerView(forSection:)"))]
    pub fn footer_view(&self, section: isize) -> Option<UiTableViewHeaderFooterView> {
        let _ = section;
        match self.absent {}
    }

    /// `UIKit.UITableView.scrollToRow(at:at:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollToRow(at:at:animated:)")
    )]
    pub fn scroll_to_row(
        &self,
        index_path: &IndexPath,
        scroll_position: UiTableViewScrollPosition,
        animated: bool,
    ) {
        let _ = (index_path, scroll_position, animated);
        match self.absent {}
    }

    /// `UIKit.UITableView.scrollToNearestSelectedRow(at:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollToNearestSelectedRow(at:animated:)")
    )]
    pub fn scroll_to_nearest_selected_row(
        &self,
        scroll_position: UiTableViewScrollPosition,
        animated: bool,
    ) {
        let _ = (scroll_position, animated);
        match self.absent {}
    }

    /// `UIKit.UITableView.beginUpdates()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginUpdates()"))]
    pub fn begin_updates(&self) {
        match self.absent {}
    }

    /// `UIKit.UITableView.endUpdates()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endUpdates()"))]
    pub fn end_updates(&self) {
        match self.absent {}
    }

    /// `UIKit.UITableView.insertSections(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertSections(_:with:)"))]
    pub fn insert_sections(&self, sections: &IndexSet, animation: UiTableViewRowAnimation) {
        let _ = (sections, animation);
        match self.absent {}
    }

    /// `UIKit.UITableView.deleteSections(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteSections(_:with:)"))]
    pub fn delete_sections(&self, sections: &IndexSet, animation: UiTableViewRowAnimation) {
        let _ = (sections, animation);
        match self.absent {}
    }
}
