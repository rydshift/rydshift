// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableView {
    /// Sets `UIKit.UITableView.sectionFooterHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionFooterHeight", set))]
    pub fn set_section_footer_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.estimatedRowHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "estimatedRowHeight"))]
    pub fn estimated_row_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.estimatedRowHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "estimatedRowHeight", set))]
    pub fn set_estimated_row_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.estimatedSectionHeaderHeight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "estimatedSectionHeaderHeight")
    )]
    pub fn estimated_section_header_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.estimatedSectionHeaderHeight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "estimatedSectionHeaderHeight", set)
    )]
    pub fn set_estimated_section_header_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.estimatedSectionFooterHeight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "estimatedSectionFooterHeight")
    )]
    pub fn estimated_section_footer_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.estimatedSectionFooterHeight`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "estimatedSectionFooterHeight", set)
    )]
    pub fn set_estimated_section_footer_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.fillerRowHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fillerRowHeight"))]
    pub fn filler_row_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.fillerRowHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fillerRowHeight", set))]
    pub fn set_filler_row_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.sectionHeaderTopPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionHeaderTopPadding"))]
    pub fn section_header_top_padding(&self) -> f64 {
        match self.absent {}
    }
}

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
    pub fn set_separator_inset(&self, value: &UiEdgeInsets) {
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
