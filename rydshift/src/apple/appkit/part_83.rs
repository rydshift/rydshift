// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCell {
    /// `AppKit.NSCell.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.cellAttribute(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cellAttribute(_:)"))]
    pub fn cell_attribute(&self, parameter: NsCellAttribute) -> isize {
        let _ = parameter;
        match self.absent {}
    }

    /// `AppKit.NSCell.setCellAttribute(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setCellAttribute(_:to:)"))]
    pub fn set_cell_attribute(&self, parameter: NsCellAttribute, value: isize) {
        let _ = (parameter, value);
        match self.absent {}
    }

    /// `AppKit.NSCell.imageRect(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "imageRect(forBounds:)"))]
    pub fn image_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSCell.titleRect(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "titleRect(forBounds:)"))]
    pub fn title_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSCell.drawingRect(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawingRect(forBounds:)"))]
    pub fn drawing_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSCell.cellSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cellSize"))]
    pub fn cell_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSCell.cellSize(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cellSize(forBounds:)"))]
    pub fn cell_size_for_bounds(&self, rect: CgRect) -> CgSize {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSCell.highlightColor(withFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "highlightColor(withFrame:in:)")
    )]
    pub fn highlight_color(&self, cell_frame: CgRect, control_view: &NsView) -> Option<NsColor> {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }
}

impl NsCell {
    /// `AppKit.NSCell.calcDrawInfo(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "calcDrawInfo(_:)"))]
    pub fn calc_draw_info(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSCell.setUpFieldEditorAttributes(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setUpFieldEditorAttributes(_:)")
    )]
    pub fn set_up_field_editor_attributes(&self, text_obj: &NsText) -> NsText {
        let _ = text_obj;
        match self.absent {}
    }

    /// `AppKit.NSCell.drawInterior(withFrame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawInterior(withFrame:in:)"))]
    pub fn draw_interior(&self, cell_frame: CgRect, control_view: &NsView) {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSCell.draw(withFrame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(withFrame:in:)"))]
    pub fn draw_with_frame_in(&self, cell_frame: CgRect, control_view: &NsView) {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSCell.highlight(_:withFrame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "highlight(_:withFrame:in:)"))]
    pub fn highlight(&self, flag: bool, cell_frame: CgRect, control_view: &NsView) {
        let _ = (flag, cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSCell.mouseDownFlags`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mouseDownFlags"))]
    pub fn mouse_down_flags(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSCell.startTracking(at:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startTracking(at:in:)"))]
    pub fn start_tracking(&self, start_point: CgPoint, control_view: &NsView) -> bool {
        let _ = (start_point, control_view);
        match self.absent {}
    }

    /// `AppKit.NSCell.continueTracking(last:current:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "continueTracking(last:current:in:)")
    )]
    pub fn continue_tracking(
        &self,
        last_point: CgPoint,
        current_point: CgPoint,
        control_view: &NsView,
    ) -> bool {
        let _ = (last_point, current_point, control_view);
        match self.absent {}
    }

    /// `AppKit.NSCell.stopTracking(last:current:in:mouseIsUp:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "stopTracking(last:current:in:mouseIsUp:)")
    )]
    pub fn stop_tracking(
        &self,
        last_point: CgPoint,
        stop_point: CgPoint,
        control_view: &NsView,
        flag: bool,
    ) {
        let _ = (last_point, stop_point, control_view, flag);
        match self.absent {}
    }

    /// `AppKit.NSCell.trackMouse(with:in:of:untilMouseUp:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "trackMouse(with:in:of:untilMouseUp:)")
    )]
    pub fn track_mouse(
        &self,
        event: &NsEvent,
        cell_frame: CgRect,
        control_view: &NsView,
        flag: bool,
    ) -> bool {
        let _ = (event, cell_frame, control_view, flag);
        match self.absent {}
    }
}
