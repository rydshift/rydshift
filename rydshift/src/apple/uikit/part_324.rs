// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewController {
    /// `UIKit.UITableViewController.scrollViewDidScroll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollViewDidScroll(_:)"))]
    pub fn scroll_view_did_scroll(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.scrollViewDidZoom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scrollViewDidZoom(_:)"))]
    pub fn scroll_view_did_zoom(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.scrollViewWillBeginDragging(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewWillBeginDragging(_:)")
    )]
    pub fn scroll_view_will_begin_dragging(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.scrollViewDidEndDragging(_:willDecelerate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewDidEndDragging(_:willDecelerate:)")
    )]
    pub fn scroll_view_did_end_dragging(&self, scroll_view: &UiScrollView, decelerate: bool) {
        let _ = (scroll_view, decelerate);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.scrollViewWillBeginDecelerating(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewWillBeginDecelerating(_:)")
    )]
    pub fn scroll_view_will_begin_decelerating(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.scrollViewDidEndDecelerating(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewDidEndDecelerating(_:)")
    )]
    pub fn scroll_view_did_end_decelerating(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.scrollViewDidEndScrollingAnimation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewDidEndScrollingAnimation(_:)")
    )]
    pub fn scroll_view_did_end_scrolling_animation(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.viewForZooming(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewForZooming(in:)"))]
    pub fn view_for_zooming(&self, scroll_view: &UiScrollView) -> Option<UiView> {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.scrollViewWillBeginZooming(_:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewWillBeginZooming(_:with:)")
    )]
    pub fn scroll_view_will_begin_zooming(
        &self,
        scroll_view: &UiScrollView,
        view: Option<&UiView>,
    ) {
        let _ = (scroll_view, view);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.scrollViewDidEndZooming(_:with:atScale:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewDidEndZooming(_:with:atScale:)")
    )]
    pub fn scroll_view_did_end_zooming(
        &self,
        scroll_view: &UiScrollView,
        view: Option<&UiView>,
        scale: f64,
    ) {
        let _ = (scroll_view, view, scale);
        match self.absent {}
    }
}

impl UiTableViewController {
    /// `UIKit.UITableViewController.scrollViewShouldScrollToTop(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewShouldScrollToTop(_:)")
    )]
    pub fn scroll_view_should_scroll_to_top(&self, scroll_view: &UiScrollView) -> bool {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.scrollViewDidScrollToTop(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewDidScrollToTop(_:)")
    )]
    pub fn scroll_view_did_scroll_to_top(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.scrollViewDidChangeAdjustedContentInset(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewDidChangeAdjustedContentInset(_:)")
    )]
    pub fn scroll_view_did_change_adjusted_content_inset(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:numberOfRowsInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:numberOfRowsInSection:)")
    )]
    pub fn table_view_number_of_rows_in_section(
        &self,
        table_view: &UiTableView,
        section: isize,
    ) -> isize {
        let _ = (table_view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:cellForRowAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tableView(_:cellForRowAt:)"))]
    pub fn table_view_cell_for_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> UiTableViewCell {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.numberOfSections(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "numberOfSections(in:)"))]
    pub fn number_of_sections(&self, table_view: &UiTableView) -> isize {
        let _ = table_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:titleForHeaderInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:titleForHeaderInSection:)")
    )]
    pub fn table_view_title_for_header_in_section(
        &self,
        table_view: &UiTableView,
        section: isize,
    ) -> Option<String> {
        let _ = (table_view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:titleForFooterInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:titleForFooterInSection:)")
    )]
    pub fn table_view_title_for_footer_in_section(
        &self,
        table_view: &UiTableView,
        section: isize,
    ) -> Option<String> {
        let _ = (table_view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:canEditRowAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tableView(_:canEditRowAt:)"))]
    pub fn table_view_can_edit_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:canMoveRowAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tableView(_:canMoveRowAt:)"))]
    pub fn table_view_can_move_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        match self.absent {}
    }
}
