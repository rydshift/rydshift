// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewController {
    /// `UIKit.UITableViewController.init(style:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(style:)"))]
    pub fn with_style(main: MainThread, style: UiTableViewStyle) -> UiTableViewController {
        let _ = style;
        main.never()
    }

    /// `UIKit.UITableViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiTableViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UITableViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTableViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITableViewController.tableView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableView"))]
    pub fn table_view(&self) -> Option<UiTableView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewController.tableView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableView", set))]
    pub fn set_table_view(&self, value: Option<&UiTableView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.clearsSelectionOnViewWillAppear`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "clearsSelectionOnViewWillAppear")
    )]
    pub fn clears_selection_on_view_will_appear(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewController.clearsSelectionOnViewWillAppear`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "clearsSelectionOnViewWillAppear", set)
    )]
    pub fn set_clears_selection_on_view_will_appear(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.refreshControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "refreshControl"))]
    pub fn refresh_control(&self) -> Option<UiRefreshControl> {
        match self.absent {}
    }

    /// Sets `UIKit.UITableViewController.refreshControl`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "refreshControl", set))]
    pub fn set_refresh_control(&self, value: Option<&UiRefreshControl>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTableViewController {
        main.never()
    }
}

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
