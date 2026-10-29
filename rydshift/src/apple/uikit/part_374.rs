// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableView {
    /// `UIKit.UITableView.init(frame:style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:style:)"))]
    pub fn with_frame_style(
        main: MainThread,
        frame: CgRect,
        style: UiTableViewStyle,
    ) -> UiTableView {
        let _ = (frame, style);
        main.never()
    }

    /// `UIKit.UITableView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTableView> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITableView.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> UiTableViewStyle {
        match self.absent {}
    }

    /// `UIKit.UITableView.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource"))]
    pub fn data_source(&self) -> Option<AnyUiTableViewDataSource> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource", set))]
    pub fn set_data_source(&self, value: Option<&AnyUiTableViewDataSource>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiTableViewDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiTableViewDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.prefetchDataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefetchDataSource"))]
    pub fn prefetch_data_source(&self) -> Option<AnyUiTableViewDataSourcePrefetching> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.prefetchDataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefetchDataSource", set))]
    pub fn set_prefetch_data_source(&self, value: Option<&AnyUiTableViewDataSourcePrefetching>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.isPrefetchingEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPrefetchingEnabled"))]
    pub fn is_prefetching_enabled(&self) -> bool {
        match self.absent {}
    }
}

impl UiTableView {
    /// Sets `UIKit.UITableView.isPrefetchingEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPrefetchingEnabled", set))]
    pub fn set_is_prefetching_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.dragDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dragDelegate"))]
    pub fn drag_delegate(&self) -> Option<AnyUiTableViewDragDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.dragDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dragDelegate", set))]
    pub fn set_drag_delegate(&self, value: Option<&AnyUiTableViewDragDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.dropDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropDelegate"))]
    pub fn drop_delegate(&self) -> Option<AnyUiTableViewDropDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.dropDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dropDelegate", set))]
    pub fn set_drop_delegate(&self, value: Option<&AnyUiTableViewDropDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.rowHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowHeight"))]
    pub fn row_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.rowHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowHeight", set))]
    pub fn set_row_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.sectionHeaderHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionHeaderHeight"))]
    pub fn section_header_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UITableView.sectionHeaderHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionHeaderHeight", set))]
    pub fn set_section_header_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableView.sectionFooterHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sectionFooterHeight"))]
    pub fn section_footer_height(&self) -> f64 {
        match self.absent {}
    }
}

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
