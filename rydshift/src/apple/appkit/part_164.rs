// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsImage {
    /// `AppKit.NSImage.prefersColorMatch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersColorMatch"))]
    pub fn prefers_color_match(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSImage.prefersColorMatch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "prefersColorMatch", set))]
    pub fn set_prefers_color_match(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImage.matchesOnMultipleResolution`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "matchesOnMultipleResolution")
    )]
    pub fn matches_on_multiple_resolution(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSImage.matchesOnMultipleResolution`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "matchesOnMultipleResolution", set)
    )]
    pub fn set_matches_on_multiple_resolution(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImage.matchesOnlyOnBestFittingAxis`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "matchesOnlyOnBestFittingAxis")
    )]
    pub fn matches_only_on_best_fitting_axis(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSImage.matchesOnlyOnBestFittingAxis`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "matchesOnlyOnBestFittingAxis", set)
    )]
    pub fn set_matches_only_on_best_fitting_axis(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImage.draw(at:from:operation:fraction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draw(at:from:operation:fraction:)")
    )]
    pub fn draw_at_from_operation_fraction(
        &self,
        point: CgPoint,
        from_rect: CgRect,
        op: NsCompositingOperation,
        delta: f64,
    ) {
        let _ = (point, from_rect, op, delta);
        match self.absent {}
    }

    /// `AppKit.NSImage.draw(in:from:operation:fraction:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draw(in:from:operation:fraction:)")
    )]
    pub fn draw_in_from_operation_fraction(
        &self,
        rect: CgRect,
        from_rect: CgRect,
        op: NsCompositingOperation,
        delta: f64,
    ) {
        let _ = (rect, from_rect, op, delta);
        match self.absent {}
    }

    /// `AppKit.NSImage.drawRepresentation(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawRepresentation(_:in:)"))]
    pub fn draw_representation(&self, image_rep: &NsImageRep, rect: CgRect) -> bool {
        let _ = (image_rep, rect);
        match self.absent {}
    }

    /// `AppKit.NSImage.draw(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(in:)"))]
    pub fn draw_in(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }
}

impl NsImage {
    /// `AppKit.NSImage.recache()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "recache()"))]
    pub fn recache(&self) {
        match self.absent {}
    }

    /// `AppKit.NSImage.tiffRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tiffRepresentation"))]
    pub fn tiff_representation(&self) -> Option<Vec<u8>> {
        match self.absent {}
    }

    /// `AppKit.NSImage.tiffRepresentation(using:factor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tiffRepresentation(using:factor:)")
    )]
    pub fn tiff_representation_using_factor(
        &self,
        comp: NsBitmapImageRepTiffCompression,
        factor: f32,
    ) -> Option<Vec<u8>> {
        let _ = (comp, factor);
        match self.absent {}
    }

    /// `AppKit.NSImage.representations`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "representations"))]
    pub fn representations(&self) -> Vec<NsImageRep> {
        match self.absent {}
    }

    /// `AppKit.NSImage.addRepresentations(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addRepresentations(_:)"))]
    pub fn add_representations(&self, image_reps: &[&NsImageRep]) {
        let _ = image_reps;
        match self.absent {}
    }

    /// `AppKit.NSImage.addRepresentation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addRepresentation(_:)"))]
    pub fn add_representation(&self, image_rep: &NsImageRep) {
        let _ = image_rep;
        match self.absent {}
    }

    /// `AppKit.NSImage.removeRepresentation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeRepresentation(_:)"))]
    pub fn remove_representation(&self, image_rep: &NsImageRep) {
        let _ = image_rep;
        match self.absent {}
    }

    /// `AppKit.NSImage.isValid`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isValid"))]
    pub fn is_valid(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSImage.imageTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "imageTypes"))]
    pub fn image_types(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `AppKit.NSImage.imageUnfilteredTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "imageUnfilteredTypes")
    )]
    pub fn image_unfiltered_types(platform: Platform) -> Vec<String> {
        platform.never()
    }
}

impl NsImage {
    /// `AppKit.NSImage.canInit(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "canInit(with:)"))]
    pub fn can_init(platform: Platform, pasteboard: &NsPasteboard) -> bool {
        let _ = pasteboard;
        platform.never()
    }

    /// `AppKit.NSImage.cacheMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cacheMode"))]
    pub fn cache_mode(&self) -> NsImageCacheMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSImage.cacheMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cacheMode", set))]
    pub fn set_cache_mode(&self, value: NsImageCacheMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImage.alignmentRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignmentRect"))]
    pub fn alignment_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSImage.alignmentRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignmentRect", set))]
    pub fn set_alignment_rect(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImage.isTemplate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTemplate"))]
    pub fn is_template(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSImage.isTemplate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTemplate", set))]
    pub fn set_is_template(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImage.accessibilityDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityDescription"))]
    pub fn accessibility_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSImage.accessibilityDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "accessibilityDescription", set)
    )]
    pub fn set_accessibility_description(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImage.init(cgImage:size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgImage:size:)"))]
    pub fn with_cg_image_size(platform: Platform, cg_image: &CgImage, size: CgSize) -> NsImage {
        let _ = (cg_image, size);
        platform.never()
    }
}
