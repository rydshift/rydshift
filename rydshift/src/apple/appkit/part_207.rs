// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsGraphicsContext {
    /// `AppKit.NSGraphicsContext.init(bitmapImageRep:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(bitmapImageRep:)"))]
    pub fn with_bitmap_image_rep(
        platform: Platform,
        bitmap_rep: &NsBitmapImageRep,
    ) -> Option<NsGraphicsContext> {
        let _ = bitmap_rep;
        platform.never()
    }

    /// `AppKit.NSGraphicsContext.init(cgContext:flipped:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgContext:flipped:)"))]
    pub fn with_cg_context_flipped(
        platform: Platform,
        graphics_port: &CgContext,
        initial_flipped_state: bool,
    ) -> NsGraphicsContext {
        let _ = (graphics_port, initial_flipped_state);
        platform.never()
    }

    /// `AppKit.NSGraphicsContext.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> Option<NsGraphicsContext> {
        platform.never()
    }

    /// Sets `AppKit.NSGraphicsContext.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current", set))]
    pub fn set_current(platform: Platform, value: Option<&NsGraphicsContext>) {
        let _ = value;
        platform.never()
    }

    /// `AppKit.NSGraphicsContext.currentContextDrawingToScreen()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "currentContextDrawingToScreen()")
    )]
    pub fn current_context_drawing_to_screen(platform: Platform) -> bool {
        platform.never()
    }

    /// `AppKit.NSGraphicsContext.isDrawingToScreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDrawingToScreen"))]
    pub fn is_drawing_to_screen(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSGraphicsContext.flushGraphics()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "flushGraphics()"))]
    pub fn flush_graphics(&self) {
        match self.absent {}
    }

    /// `AppKit.NSGraphicsContext.cgContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgContext"))]
    pub fn cg_context(&self) -> CgContext {
        match self.absent {}
    }

    /// `AppKit.NSGraphicsContext.isFlipped`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFlipped"))]
    pub fn is_flipped(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSGraphicsContext.shouldAntialias`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldAntialias"))]
    pub fn should_antialias(&self) -> bool {
        match self.absent {}
    }
}

impl NsGraphicsContext {
    /// Sets `AppKit.NSGraphicsContext.shouldAntialias`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldAntialias", set))]
    pub fn set_should_antialias(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGraphicsContext.imageInterpolation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageInterpolation"))]
    pub fn image_interpolation(&self) -> NsImageInterpolation {
        match self.absent {}
    }

    /// Sets `AppKit.NSGraphicsContext.imageInterpolation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageInterpolation", set))]
    pub fn set_image_interpolation(&self, value: NsImageInterpolation) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGraphicsContext.patternPhase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "patternPhase"))]
    pub fn pattern_phase(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `AppKit.NSGraphicsContext.patternPhase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "patternPhase", set))]
    pub fn set_pattern_phase(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGraphicsContext.compositingOperation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "compositingOperation"))]
    pub fn compositing_operation(&self) -> NsCompositingOperation {
        match self.absent {}
    }

    /// Sets `AppKit.NSGraphicsContext.compositingOperation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "compositingOperation", set))]
    pub fn set_compositing_operation(&self, value: NsCompositingOperation) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGraphicsContext.colorRenderingIntent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorRenderingIntent"))]
    pub fn color_rendering_intent(&self) -> NsColorRenderingIntent {
        match self.absent {}
    }

    /// Sets `AppKit.NSGraphicsContext.colorRenderingIntent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorRenderingIntent", set))]
    pub fn set_color_rendering_intent(&self, value: NsColorRenderingIntent) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSGraphicsContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsGraphicsContext {
        platform.never()
    }
}

/// `AppKit.NSGraphicsContext.AttributeKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSGraphicsContext.AttributeKey")
)]
pub struct NsGraphicsContextAttributeKey {
    pub(crate) absent: Absent,
}

impl Clone for NsGraphicsContextAttributeKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsGraphicsContextAttributeKey {
    /// `AppKit.NSGraphicsContext.AttributeKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsGraphicsContextAttributeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSGraphicsContext.AttributeKey.destination`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "destination"))]
    pub fn destination(platform: Platform) -> NsGraphicsContextAttributeKey {
        platform.never()
    }

    /// `AppKit.NSGraphicsContext.AttributeKey.representationFormat`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "representationFormat")
    )]
    pub fn representation_format(platform: Platform) -> NsGraphicsContextAttributeKey {
        platform.never()
    }
}

/// `AppKit.NSGraphicsContext.RepresentationFormatName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSGraphicsContext.RepresentationFormatName")
)]
pub struct NsGraphicsContextRepresentationFormatName {
    pub(crate) absent: Absent,
}

impl Clone for NsGraphicsContextRepresentationFormatName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsGraphicsContextRepresentationFormatName {
    /// `AppKit.NSGraphicsContext.RepresentationFormatName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsGraphicsContextRepresentationFormatName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSGraphicsContext.RepresentationFormatName.postScript`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "postScript"))]
    pub fn post_script(platform: Platform) -> NsGraphicsContextRepresentationFormatName {
        platform.never()
    }

    /// `AppKit.NSGraphicsContext.RepresentationFormatName.pdf`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pdf"))]
    pub fn pdf(platform: Platform) -> NsGraphicsContextRepresentationFormatName {
        platform.never()
    }
}
