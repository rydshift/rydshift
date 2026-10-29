// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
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
}

impl NsView {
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

    /// `AppKit.NSView.convert(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:to:)"))]
    pub fn convert_to_cg_size(&self, size: CgSize, view: Option<&NsView>) -> CgSize {
        let _ = (size, view);
        match self.absent {}
    }

    /// `AppKit.NSView.convert(_:from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:from:)"))]
    pub fn convert_from_cg_rect(&self, rect: CgRect, view: Option<&NsView>) -> CgRect {
        let _ = (rect, view);
        match self.absent {}
    }

    /// `AppKit.NSView.convert(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convert(_:to:)"))]
    pub fn convert_to_cg_rect(&self, rect: CgRect, view: Option<&NsView>) -> CgRect {
        let _ = (rect, view);
        match self.absent {}
    }

    /// `AppKit.NSView.centerScanRect(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "centerScanRect(_:)"))]
    pub fn center_scan_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.convertToBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToBacking(_:)"))]
    pub fn convert_to_backing_cg_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSView.convertFromBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertFromBacking(_:)"))]
    pub fn convert_from_backing_cg_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSView.convertToBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToBacking(_:)"))]
    pub fn convert_to_backing_cg_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSView.convertFromBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertFromBacking(_:)"))]
    pub fn convert_from_backing_cg_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSView.convertToBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToBacking(_:)"))]
    pub fn convert_to_backing_cg_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.convertFromBacking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertFromBacking(_:)"))]
    pub fn convert_from_backing_cg_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.convertToLayer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToLayer(_:)"))]
    pub fn convert_to_layer_cg_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSView.convertFromLayer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertFromLayer(_:)"))]
    pub fn convert_from_layer_cg_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSView.convertToLayer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertToLayer(_:)"))]
    pub fn convert_to_layer_cg_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSView.convertFromLayer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "convertFromLayer(_:)"))]
    pub fn convert_from_layer_cg_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }
}
