// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.didUpdateTrackingAreasNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didUpdateTrackingAreasNotification")
    )]
    pub fn did_update_tracking_areas_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSView.addLayoutGuide(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addLayoutGuide(_:)"))]
    pub fn add_layout_guide(&self, guide: &NsLayoutGuide) {
        let _ = guide;
        match self.absent {}
    }

    /// `AppKit.NSView.removeLayoutGuide(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeLayoutGuide(_:)"))]
    pub fn remove_layout_guide(&self, guide: &NsLayoutGuide) {
        let _ = guide;
        match self.absent {}
    }

    /// `AppKit.NSView.layoutGuides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutGuides"))]
    pub fn layout_guides(&self) -> Vec<NsLayoutGuide> {
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:shouldMove:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:shouldMove:)"))]
    pub fn ruler_view_should_move(&self, ruler: &NsRulerView, marker: &NsRulerMarker) -> bool {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:willMove:toLocation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rulerView(_:willMove:toLocation:)")
    )]
    pub fn ruler_view_will_move_to_location(
        &self,
        ruler: &NsRulerView,
        marker: &NsRulerMarker,
        location: f64,
    ) -> f64 {
        let _ = (ruler, marker, location);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:didMove:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:didMove:)"))]
    pub fn ruler_view_did_move(&self, ruler: &NsRulerView, marker: &NsRulerMarker) {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:shouldRemove:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:shouldRemove:)"))]
    pub fn ruler_view_should_remove(&self, ruler: &NsRulerView, marker: &NsRulerMarker) -> bool {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:didRemove:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:didRemove:)"))]
    pub fn ruler_view_did_remove(&self, ruler: &NsRulerView, marker: &NsRulerMarker) {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:shouldAdd:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:shouldAdd:)"))]
    pub fn ruler_view_should_add(&self, ruler: &NsRulerView, marker: &NsRulerMarker) -> bool {
        let _ = (ruler, marker);
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.rulerView(_:willAdd:atLocation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rulerView(_:willAdd:atLocation:)")
    )]
    pub fn ruler_view_will_add_at_location(
        &self,
        ruler: &NsRulerView,
        marker: &NsRulerMarker,
        location: f64,
    ) -> f64 {
        let _ = (ruler, marker, location);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:didAdd:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:didAdd:)"))]
    pub fn ruler_view_did_add(&self, ruler: &NsRulerView, marker: &NsRulerMarker) {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:handleMouseDownWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rulerView(_:handleMouseDownWith:)")
    )]
    pub fn ruler_view_handle_mouse_down_with(&self, ruler: &NsRulerView, event: &NsEvent) {
        let _ = (ruler, event);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:willSetClientView:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rulerView(_:willSetClientView:)")
    )]
    pub fn ruler_view_will_set_client_view(&self, ruler: &NsRulerView, new_client: &NsView) {
        let _ = (ruler, new_client);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:locationFor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:locationFor:)"))]
    pub fn ruler_view_location_for(&self, ruler: &NsRulerView, point: CgPoint) -> f64 {
        let _ = (ruler, point);
        match self.absent {}
    }

    /// `AppKit.NSView.rulerView(_:pointForLocation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rulerView(_:pointForLocation:)")
    )]
    pub fn ruler_view_point_for_location(&self, ruler: &NsRulerView, point: f64) -> CgPoint {
        let _ = (ruler, point);
        match self.absent {}
    }

    /// `AppKit.NSView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsView {
        main.never()
    }

    /// `AppKit.NSView.accessibilityLayoutPoint(forScreenPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLayoutPoint(forScreenPoint:)")
    )]
    pub fn accessibility_layout_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSView.accessibilityLayoutSize(forScreenSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLayoutSize(forScreenSize:)")
    )]
    pub fn accessibility_layout_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSView.accessibilityScreenPoint(forLayoutPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityScreenPoint(forLayoutPoint:)")
    )]
    pub fn accessibility_screen_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }
}
