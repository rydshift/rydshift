// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsRulerView {
    /// Sets `AppKit.NSRulerView.ruleThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ruleThickness", set))]
    pub fn set_rule_thickness(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.reservedThicknessForMarkers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "reservedThicknessForMarkers")
    )]
    pub fn reserved_thickness_for_markers(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerView.reservedThicknessForMarkers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "reservedThicknessForMarkers", set)
    )]
    pub fn set_reserved_thickness_for_markers(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.reservedThicknessForAccessoryView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "reservedThicknessForAccessoryView")
    )]
    pub fn reserved_thickness_for_accessory_view(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerView.reservedThicknessForAccessoryView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "reservedThicknessForAccessoryView", set)
    )]
    pub fn set_reserved_thickness_for_accessory_view(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.measurementUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "measurementUnits"))]
    pub fn measurement_units(&self) -> NsRulerViewUnitName {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerView.measurementUnits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "measurementUnits", set))]
    pub fn set_measurement_units(&self, value: &NsRulerViewUnitName) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.originOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "originOffset"))]
    pub fn origin_offset(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerView.originOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "originOffset", set))]
    pub fn set_origin_offset(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.clientView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clientView"))]
    pub fn client_view(&self) -> Option<NsView> {
        match self.absent {}
    }
}

impl NsRulerView {
    /// Sets `AppKit.NSRulerView.clientView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clientView", set))]
    pub fn set_client_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.addMarker(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addMarker(_:)"))]
    pub fn add_marker(&self, marker: &NsRulerMarker) {
        let _ = marker;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.removeMarker(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeMarker(_:)"))]
    pub fn remove_marker(&self, marker: &NsRulerMarker) {
        let _ = marker;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.markers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "markers"))]
    pub fn markers(&self) -> Option<Vec<NsRulerMarker>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerView.markers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "markers", set))]
    pub fn set_markers(&self, value: Option<&[&NsRulerMarker]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.trackMarker(_:withMouseEvent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "trackMarker(_:withMouseEvent:)")
    )]
    pub fn track_marker(&self, marker: &NsRulerMarker, event: &NsEvent) -> bool {
        let _ = (marker, event);
        match self.absent {}
    }

    /// `AppKit.NSRulerView.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView"))]
    pub fn accessory_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerView.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView", set))]
    pub fn set_accessory_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.moveRulerline(fromLocation:toLocation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "moveRulerline(fromLocation:toLocation:)")
    )]
    pub fn move_rulerline(&self, old_location: f64, new_location: f64) {
        let _ = (old_location, new_location);
        match self.absent {}
    }

    /// `AppKit.NSRulerView.invalidateHashMarks()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invalidateHashMarks()"))]
    pub fn invalidate_hash_marks(&self) {
        match self.absent {}
    }
}

impl NsRulerView {
    /// `AppKit.NSRulerView.drawHashMarksAndLabels(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawHashMarksAndLabels(in:)"))]
    pub fn draw_hash_marks_and_labels(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.drawMarkers(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawMarkers(in:)"))]
    pub fn draw_markers(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.isFlipped`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFlipped"))]
    pub fn is_flipped(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSRulerView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsRulerView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSRulerView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsRulerView {
        main.never()
    }
}

/// `AppKit.NSRulerView.Orientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSRulerView.Orientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsRulerViewOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "horizontalRuler"))]
    HorizontalRuler,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "verticalRuler"))]
    VerticalRuler,
}

/// `AppKit.NSRulerView.UnitName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSRulerView.UnitName")
)]
pub struct NsRulerViewUnitName {
    pub(crate) absent: Absent,
}

impl Clone for NsRulerViewUnitName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
