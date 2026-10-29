// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewController {
    /// `UIKit.UITableViewController.tableView(_:didHighlightRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:didHighlightRowAt:)")
    )]
    pub fn table_view_did_highlight_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:didUnhighlightRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:didUnhighlightRowAt:)")
    )]
    pub fn table_view_did_unhighlight_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:willSelectRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:willSelectRowAt:)")
    )]
    pub fn table_view_will_select_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> Option<IndexPath> {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:willDeselectRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:willDeselectRowAt:)")
    )]
    pub fn table_view_will_deselect_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> Option<IndexPath> {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:didSelectRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:didSelectRowAt:)")
    )]
    pub fn table_view_did_select_row_at(&self, table_view: &UiTableView, index_path: &IndexPath) {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:didDeselectRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:didDeselectRowAt:)")
    )]
    pub fn table_view_did_deselect_row_at(&self, table_view: &UiTableView, index_path: &IndexPath) {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:canPerformPrimaryActionForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:canPerformPrimaryActionForRowAt:)")
    )]
    pub fn table_view_can_perform_primary_action_for_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:performPrimaryActionForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:performPrimaryActionForRowAt:)")
    )]
    pub fn table_view_perform_primary_action_for_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:editingStyleForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:editingStyleForRowAt:)")
    )]
    pub fn table_view_editing_style_for_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> UiTableViewCellEditingStyle {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:titleForDeleteConfirmationButtonForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:titleForDeleteConfirmationButtonForRowAt:)")
    )]
    pub fn table_view_title_for_delete_confirmation_button_for_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> Option<String> {
        let _ = (table_view, index_path);
        match self.absent {}
    }
}
