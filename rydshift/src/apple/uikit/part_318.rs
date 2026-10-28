// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableView {
    /// Sets `UIKit.UITableView.cellLayoutMarginsFollowReadableWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "cellLayoutMarginsFollowReadableWidth", set)
    )]
    pub fn set_cell_layout_margins_follow_readable_width(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.insetsContentViewsToSafeArea`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "insetsContentViewsToSafeArea")
    )]
    pub fn insets_content_views_to_safe_area(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.insetsContentViewsToSafeArea`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "insetsContentViewsToSafeArea", set)
    )]
    pub fn set_insets_content_views_to_safe_area(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.tableHeaderView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableHeaderView"))]
    pub fn table_header_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.tableHeaderView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableHeaderView", set))]
    pub fn set_table_header_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.tableFooterView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableFooterView"))]
    pub fn table_footer_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.tableFooterView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableFooterView", set))]
    pub fn set_table_footer_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.dequeueReusableCell(withIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dequeueReusableCell(withIdentifier:)")
    )]
    pub fn dequeue_reusable_cell_with_identifier(
        &self,
        identifier: &str,
    ) -> Option<UiTableViewCell> {
        let _ = identifier;
        match self.absent {}
    }

    /// `UIKit.UITableView.dequeueReusableCell(withIdentifier:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dequeueReusableCell(withIdentifier:for:)")
    )]
    pub fn dequeue_reusable_cell_with_identifier_for(
        &self,
        identifier: &str,
        index_path: &IndexPath,
    ) -> UiTableViewCell {
        let _ = (identifier, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableView.dequeueReusableHeaderFooterView(withIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dequeueReusableHeaderFooterView(withIdentifier:)")
    )]
    pub fn dequeue_reusable_header_footer_view(
        &self,
        identifier: &str,
    ) -> Option<UiTableViewHeaderFooterView> {
        let _ = identifier;
        match self.absent {}
    }
}

impl UiTableView {
    /// `UIKit.UITableView.register(_:forCellReuseIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "register(_:forCellReuseIdentifier:)")
    )]
    pub fn register_for_cell_reuse_identifier(&self, nib: Option<&UiNib>, identifier: &str) {
        let _ = (nib, identifier);
        match self.absent {}
    }

    /// `UIKit.UITableView.register(_:forHeaderFooterViewReuseIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "register(_:forHeaderFooterViewReuseIdentifier:)")
    )]
    pub fn register_for_header_footer_view_reuse_identifier(
        &self,
        nib: Option<&UiNib>,
        identifier: &str,
    ) {
        let _ = (nib, identifier);
        match self.absent {}
    }

    /// `UIKit.UITableView.remembersLastFocusedIndexPath`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "remembersLastFocusedIndexPath")
    )]
    pub fn remembers_last_focused_index_path(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.remembersLastFocusedIndexPath`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "remembersLastFocusedIndexPath", set)
    )]
    pub fn set_remembers_last_focused_index_path(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.selectionFollowsFocus`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionFollowsFocus"))]
    pub fn selection_follows_focus(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.selectionFollowsFocus`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectionFollowsFocus", set)
    )]
    pub fn set_selection_follows_focus(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.allowsFocus`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsFocus"))]
    pub fn allows_focus(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.allowsFocus`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsFocus", set))]
    pub fn set_allows_focus(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.allowsFocusDuringEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsFocusDuringEditing"))]
    pub fn allows_focus_during_editing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.allowsFocusDuringEditing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsFocusDuringEditing", set)
    )]
    pub fn set_allows_focus_during_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
