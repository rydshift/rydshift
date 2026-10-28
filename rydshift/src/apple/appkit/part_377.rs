// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.resizeSubviews(withOldSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "resizeSubviews(withOldSize:)")
    )]
    pub fn resize_subviews(&self, old_size: CgSize) {
        let _ = old_size;
        match self.absent {}
    }

    /// `AppKit.NSView.resize(withOldSuperviewSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "resize(withOldSuperviewSize:)")
    )]
    pub fn resize(&self, old_size: CgSize) {
        let _ = old_size;
        match self.absent {}
    }

    /// `AppKit.NSView.autoresizesSubviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoresizesSubviews"))]
    pub fn autoresizes_subviews(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.autoresizesSubviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoresizesSubviews", set))]
    pub fn set_autoresizes_subviews(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.autoresizingMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoresizingMask"))]
    pub fn autoresizing_mask(&self) -> NsViewAutoresizingMask {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.autoresizingMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autoresizingMask", set))]
    pub fn set_autoresizing_mask(&self, value: &NsViewAutoresizingMask) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.setFrameOrigin(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFrameOrigin(_:)"))]
    pub fn set_frame_origin(&self, new_origin: CgPoint) {
        let _ = new_origin;
        match self.absent {}
    }

    /// `AppKit.NSView.setFrameSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFrameSize(_:)"))]
    pub fn set_frame_size(&self, new_size: CgSize) {
        let _ = new_size;
        match self.absent {}
    }

    /// `AppKit.NSView.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame"))]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame", set))]
    pub fn set_frame(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.frameRotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frameRotation"))]
    pub fn frame_rotation(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.frameRotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frameRotation", set))]
    pub fn set_frame_rotation(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.frameCenterRotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frameCenterRotation"))]
    pub fn frame_center_rotation(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.frameCenterRotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frameCenterRotation", set))]
    pub fn set_frame_center_rotation(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.setBoundsOrigin(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setBoundsOrigin(_:)"))]
    pub fn set_bounds_origin(&self, new_origin: CgPoint) {
        let _ = new_origin;
        match self.absent {}
    }

    /// `AppKit.NSView.setBoundsSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setBoundsSize(_:)"))]
    pub fn set_bounds_size(&self, new_size: CgSize) {
        let _ = new_size;
        match self.absent {}
    }

    /// `AppKit.NSView.boundsRotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boundsRotation"))]
    pub fn bounds_rotation(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.boundsRotation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boundsRotation", set))]
    pub fn set_bounds_rotation(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.translateOrigin(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "translateOrigin(to:)"))]
    pub fn translate_origin(&self, translation: CgPoint) {
        let _ = translation;
        match self.absent {}
    }

    /// `AppKit.NSView.scaleUnitSquare(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scaleUnitSquare(to:)"))]
    pub fn scale_unit_square(&self, new_unit_size: CgSize) {
        let _ = new_unit_size;
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.rotate(byDegrees:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rotate(byDegrees:)"))]
    pub fn rotate(&self, angle: f64) {
        let _ = angle;
        match self.absent {}
    }

    /// `AppKit.NSView.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds", set))]
    pub fn set_bounds(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.isFlipped`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFlipped"))]
    pub fn is_flipped(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.isRotatedFromBase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRotatedFromBase"))]
    pub fn is_rotated_from_base(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.isRotatedOrScaledFromBase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRotatedOrScaledFromBase"))]
    pub fn is_rotated_or_scaled_from_base(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.isOpaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOpaque"))]
    pub fn is_opaque(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.convert(_:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:from:)"))]
    pub fn convert_from_cg_point(&self, point: CgPoint, view: Option<&NsView>) -> CgPoint {
        let _ = (point, view);
        match self.absent {}
    }

    /// `AppKit.NSView.convert(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:to:)"))]
    pub fn convert_to_cg_point(&self, point: CgPoint, view: Option<&NsView>) -> CgPoint {
        let _ = (point, view);
        match self.absent {}
    }

    /// `AppKit.NSView.convert(_:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:from:)"))]
    pub fn convert_from_cg_size(&self, size: CgSize, view: Option<&NsView>) -> CgSize {
        let _ = (size, view);
        match self.absent {}
    }
}
