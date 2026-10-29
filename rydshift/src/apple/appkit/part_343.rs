// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSRulerView.Orientation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsRulerViewOrientation(pub usize);

impl NsRulerViewOrientation {
    /// `AppKit.NSRulerView.Orientation.horizontalRuler`.
    pub const HORIZONTAL_RULER: NsRulerViewOrientation = NsRulerViewOrientation(0);

    /// `AppKit.NSRulerView.Orientation.verticalRuler`.
    pub const VERTICAL_RULER: NsRulerViewOrientation = NsRulerViewOrientation(1);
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

impl NsRulerViewUnitName {
    /// `AppKit.NSRulerView.UnitName.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: &str) -> NsRulerViewUnitName {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSRulerView.UnitName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsRulerViewUnitName {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSRulerView.UnitName.inches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inches", main_actor))]
    pub fn inches(main: MainThread) -> NsRulerViewUnitName {
        main.never()
    }

    /// `AppKit.NSRulerView.UnitName.centimeters`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "centimeters", main_actor)
    )]
    pub fn centimeters(main: MainThread) -> NsRulerViewUnitName {
        main.never()
    }

    /// `AppKit.NSRulerView.UnitName.points`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "points", main_actor))]
    pub fn points(main: MainThread) -> NsRulerViewUnitName {
        main.never()
    }

    /// `AppKit.NSRulerView.UnitName.picas`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "picas", main_actor))]
    pub fn picas(main: MainThread) -> NsRulerViewUnitName {
        main.never()
    }
}

/// `AppKit.NSRunningApplication`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSRunningApplication"))]
pub struct NsRunningApplication {
    pub(crate) absent: Absent,
}

impl Clone for NsRunningApplication {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsRunningApplication {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSRunningApplication`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsRunningApplication> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsRunningApplication) -> bool {
        let _ = other;
        match self.absent {}
    }
}
