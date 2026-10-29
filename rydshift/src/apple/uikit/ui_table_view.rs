// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITableView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITableView", main_actor)
)]
pub struct UiTableView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTableView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTableView {
    /// The value as a `UIKit.UIScrollView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_scroll_view(&self) -> UiScrollView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITableView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTableView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTableView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
