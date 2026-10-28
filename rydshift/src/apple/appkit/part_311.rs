// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsRulerMarker {
    /// Sets `AppKit.NSRulerMarker.isMovable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMovable", set))]
    pub fn set_is_movable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.isRemovable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRemovable"))]
    pub fn is_removable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerMarker.isRemovable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRemovable", set))]
    pub fn set_is_removable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.isDragging`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDragging"))]
    pub fn is_dragging(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.imageRectInRuler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageRectInRuler"))]
    pub fn image_rect_in_ruler(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.thicknessRequiredInRuler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "thicknessRequiredInRuler"))]
    pub fn thickness_required_in_ruler(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.draw(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(_:)"))]
    pub fn draw(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.trackMouse(with:adding:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "trackMouse(with:adding:)"))]
    pub fn track_mouse(&self, mouse_down_event: &NsEvent, is_adding: bool) -> bool {
        let _ = (mouse_down_event, is_adding);
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSRulerView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSRulerView", main_actor)
)]
pub struct NsRulerView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsRulerView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsRulerView {
    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSRulerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsRulerView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsRulerView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsRulerView {
    /// `AppKit.NSRulerView.registerUnit(withName:abbreviation:unitToPointsConversionFactor:stepUpCycle:stepDownCycle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "registerUnit(withName:abbreviation:unitToPointsConversionFactor:stepUpCycle:stepDownCycle:)"
        )
    )]
    pub fn register_unit(
        main: MainThread,
        unit_name: &NsRulerViewUnitName,
        abbreviation: &str,
        conversion_factor: f64,
        step_up_cycle: &[&NsNumber],
        step_down_cycle: &[&NsNumber],
    ) {
        let _ = (
            unit_name,
            abbreviation,
            conversion_factor,
            step_up_cycle,
            step_down_cycle,
        );
        main.never()
    }

    /// `AppKit.NSRulerView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsRulerView {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSRulerView.init(scrollView:orientation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(scrollView:orientation:)"))]
    pub fn with_scroll_view_orientation(
        main: MainThread,
        scroll_view: Option<&NsScrollView>,
        orientation: NsRulerViewOrientation,
    ) -> NsRulerView {
        let _ = (scroll_view, orientation);
        main.never()
    }

    /// `AppKit.NSRulerView.scrollView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollView"))]
    pub fn scroll_view(&self) -> Option<NsScrollView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerView.scrollView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollView", set))]
    pub fn set_scroll_view(&self, value: Option<&NsScrollView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientation"))]
    pub fn orientation(&self) -> NsRulerViewOrientation {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerView.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientation", set))]
    pub fn set_orientation(&self, value: NsRulerViewOrientation) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerView.baselineLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baselineLocation"))]
    pub fn baseline_location(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSRulerView.requiredThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiredThickness"))]
    pub fn required_thickness(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSRulerView.ruleThickness`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ruleThickness"))]
    pub fn rule_thickness(&self) -> f64 {
        match self.absent {}
    }
}
