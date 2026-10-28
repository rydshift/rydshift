// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsImageRep {
    /// `AppKit.NSImageRep.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsImageRep {
        platform.never()
    }

    /// `AppKit.NSImageRep.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsImageRep> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSImageRep.draw()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw()"))]
    pub fn draw(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSImageRep.draw(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(at:)"))]
    pub fn draw_at(&self, point: CgPoint) -> bool {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSImageRep.draw(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(in:)"))]
    pub fn draw_in(&self, rect: CgRect) -> bool {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSImageRep.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageRep.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size", set))]
    pub fn set_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageRep.hasAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasAlpha"))]
    pub fn has_alpha(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageRep.hasAlpha`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasAlpha", set))]
    pub fn set_has_alpha(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageRep.isOpaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOpaque"))]
    pub fn is_opaque(&self) -> bool {
        match self.absent {}
    }
}

impl NsImageRep {
    /// Sets `AppKit.NSImageRep.isOpaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOpaque", set))]
    pub fn set_is_opaque(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageRep.colorSpaceName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpaceName"))]
    pub fn color_space_name(&self) -> NsColorSpaceName {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageRep.colorSpaceName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpaceName", set))]
    pub fn set_color_space_name(&self, value: &NsColorSpaceName) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageRep.bitsPerSample`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitsPerSample"))]
    pub fn bits_per_sample(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageRep.bitsPerSample`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitsPerSample", set))]
    pub fn set_bits_per_sample(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageRep.pixelsWide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pixelsWide"))]
    pub fn pixels_wide(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageRep.pixelsWide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pixelsWide", set))]
    pub fn set_pixels_wide(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageRep.pixelsHigh`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pixelsHigh"))]
    pub fn pixels_high(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSImageRep.pixelsHigh`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pixelsHigh", set))]
    pub fn set_pixels_high(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageRep.layoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutDirection"))]
    pub fn layout_direction(&self) -> NsImageLayoutDirection {
        match self.absent {}
    }
}

impl NsImageRep {
    /// Sets `AppKit.NSImageRep.layoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutDirection", set))]
    pub fn set_layout_direction(&self, value: NsImageLayoutDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSImageRep.canInit(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "canInit(with:)"))]
    pub fn can_init_with_u8(platform: Platform, data: &[u8]) -> bool {
        let _ = data;
        platform.never()
    }

    /// `AppKit.NSImageRep.imageUnfilteredTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "imageUnfilteredTypes")
    )]
    pub fn image_unfiltered_types(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `AppKit.NSImageRep.imageTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "imageTypes"))]
    pub fn image_types(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `AppKit.NSImageRep.canInit(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "canInit(with:)"))]
    pub fn can_init_with_ns_pasteboard(platform: Platform, pasteboard: &NsPasteboard) -> bool {
        let _ = pasteboard;
        platform.never()
    }

    /// `AppKit.NSImageRep.imageReps(withContentsOfFile:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "imageReps(withContentsOfFile:)")
    )]
    pub fn image_reps_with_contents_of_file(
        platform: Platform,
        filename: &str,
    ) -> Option<Vec<NsImageRep>> {
        let _ = filename;
        platform.never()
    }

    /// `AppKit.NSImageRep.init(contentsOfFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOfFile:)"))]
    pub fn with_contents_of_file(platform: Platform, filename: &str) -> Option<NsImageRep> {
        let _ = filename;
        platform.never()
    }

    /// `AppKit.NSImageRep.imageReps(withContentsOf:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "imageReps(withContentsOf:)")
    )]
    pub fn image_reps_with_contents_of(platform: Platform, url: &Url) -> Option<Vec<NsImageRep>> {
        let _ = url;
        platform.never()
    }

    /// `AppKit.NSImageRep.init(contentsOf:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOf:)"))]
    pub fn with_contents_of(platform: Platform, url: &Url) -> Option<NsImageRep> {
        let _ = url;
        platform.never()
    }

    /// `AppKit.NSImageRep.imageReps(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "imageReps(with:)"))]
    pub fn image_reps_with(
        platform: Platform,
        pasteboard: &NsPasteboard,
    ) -> Option<Vec<NsImageRep>> {
        let _ = pasteboard;
        platform.never()
    }
}
