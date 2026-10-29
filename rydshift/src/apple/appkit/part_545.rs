// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.endEditing(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endEditing(for:)"))]
    pub fn end_editing(&self, object: Option<&NsObject>) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSWindow.constrainFrameRect(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "constrainFrameRect(_:to:)"))]
    pub fn constrain_frame_rect(&self, frame_rect: CgRect, screen: Option<&NsScreen>) -> CgRect {
        let _ = (frame_rect, screen);
        match self.absent {}
    }

    /// `AppKit.NSWindow.setFrame(_:display:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFrame(_:display:)"))]
    pub fn set_frame_display(&self, frame_rect: CgRect, flag: bool) {
        let _ = (frame_rect, flag);
        match self.absent {}
    }

    /// `AppKit.NSWindow.setContentSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setContentSize(_:)"))]
    pub fn set_content_size(&self, size: CgSize) {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setFrameOrigin(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFrameOrigin(_:)"))]
    pub fn set_frame_origin(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setFrameTopLeftPoint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setFrameTopLeftPoint(_:)"))]
    pub fn set_frame_top_left_point(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSWindow.cascadeTopLeft(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cascadeTopLeft(from:)"))]
    pub fn cascade_top_left(&self, top_left_point: CgPoint) -> CgPoint {
        let _ = top_left_point;
        match self.absent {}
    }

    /// `AppKit.NSWindow.cascadingReferenceFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cascadingReferenceFrame"))]
    pub fn cascading_reference_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSWindow.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame"))]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSWindow.animationResizeTime(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animationResizeTime(_:)"))]
    pub fn animation_resize_time(&self, new_frame: CgRect) -> f64 {
        let _ = new_frame;
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.setFrame(_:display:animate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setFrame(_:display:animate:)")
    )]
    pub fn set_frame_display_animate(
        &self,
        frame_rect: CgRect,
        display_flag: bool,
        animate_flag: bool,
    ) {
        let _ = (frame_rect, display_flag, animate_flag);
        match self.absent {}
    }

    /// `AppKit.NSWindow.inLiveResize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inLiveResize"))]
    pub fn in_live_resize(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.resizeIncrements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resizeIncrements"))]
    pub fn resize_increments(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.resizeIncrements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resizeIncrements", set))]
    pub fn set_resize_increments(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.aspectRatio`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "aspectRatio"))]
    pub fn aspect_ratio(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.aspectRatio`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "aspectRatio", set))]
    pub fn set_aspect_ratio(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.contentResizeIncrements`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentResizeIncrements"))]
    pub fn content_resize_increments(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.contentResizeIncrements`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentResizeIncrements", set)
    )]
    pub fn set_content_resize_increments(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.contentAspectRatio`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentAspectRatio"))]
    pub fn content_aspect_ratio(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.contentAspectRatio`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentAspectRatio", set))]
    pub fn set_content_aspect_ratio(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.viewsNeedDisplay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewsNeedDisplay"))]
    pub fn views_need_display(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.viewsNeedDisplay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewsNeedDisplay", set))]
    pub fn set_views_need_display(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.displayIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "displayIfNeeded()"))]
    pub fn display_if_needed(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.display()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "display()"))]
    pub fn display(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.preservesContentDuringLiveResize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preservesContentDuringLiveResize")
    )]
    pub fn preserves_content_during_live_resize(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.preservesContentDuringLiveResize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preservesContentDuringLiveResize", set)
    )]
    pub fn set_preserves_content_during_live_resize(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.update()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "update()"))]
    pub fn update(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.makeFirstResponder(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "makeFirstResponder(_:)"))]
    pub fn make_first_responder(&self, responder: Option<&NsResponder>) -> bool {
        let _ = responder;
        match self.absent {}
    }

    /// `AppKit.NSWindow.firstResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstResponder"))]
    pub fn first_responder(&self) -> Option<NsResponder> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.resizeFlags`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resizeFlags"))]
    pub fn resize_flags(&self) -> NsEventModifierFlags {
        match self.absent {}
    }
}
