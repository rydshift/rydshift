// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsRulerMarker {
    /// `AppKit.NSRulerMarker.init(rulerView:markerLocation:image:imageOrigin:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rulerView:markerLocation:image:imageOrigin:)")
    )]
    pub fn with_ruler_view_marker_location_image_image_origin(
        platform: Platform,
        ruler: &NsRulerView,
        location: f64,
        image: &NsImage,
        image_origin: CgPoint,
    ) -> NsRulerMarker {
        let _ = (ruler, location, image, image_origin);
        platform.never()
    }

    /// `AppKit.NSRulerMarker.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsRulerMarker {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSRulerMarker.ruler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ruler"))]
    pub fn ruler(&self) -> Option<NsRulerView> {
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.markerLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "markerLocation"))]
    pub fn marker_location(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerMarker.markerLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "markerLocation", set))]
    pub fn set_marker_location(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> NsImage {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerMarker.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: &NsImage) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.imageOrigin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageOrigin"))]
    pub fn image_origin(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerMarker.imageOrigin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageOrigin", set))]
    pub fn set_image_origin(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSRulerMarker.isMovable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMovable"))]
    pub fn is_movable(&self) -> bool {
        match self.absent {}
    }
}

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

    /// `AppKit.NSRulerMarker.representedObject`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "representedObject"))]
    pub fn represented_object(&self) -> Option<AnyNsCopying> {
        match self.absent {}
    }

    /// Sets `AppKit.NSRulerMarker.representedObject`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "representedObject", set))]
    pub fn set_represented_object(&self, value: Option<&AnyNsCopying>) {
        let _ = value;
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
}

impl NsRulerMarker {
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
