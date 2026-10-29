// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
