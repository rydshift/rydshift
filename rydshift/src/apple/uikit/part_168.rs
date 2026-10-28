// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiImage {
    /// `UIKit.UIImage.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> Option<UiImage> {
        let _ = data;
        platform.never()
    }

    /// `UIKit.UIImage.init(data:scale:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:scale:)"))]
    pub fn with_data_scale(platform: Platform, data: &[u8], scale: f64) -> Option<UiImage> {
        let _ = (data, scale);
        platform.never()
    }

    /// `UIKit.UIImage.init(cgImage:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgImage:)"))]
    pub fn with_cg_image(platform: Platform, cg_image: &CgImage) -> UiImage {
        let _ = cg_image;
        platform.never()
    }

    /// `UIKit.UIImage.init(cgImage:scale:orientation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(cgImage:scale:orientation:)")
    )]
    pub fn with_cg_image_scale_orientation(
        platform: Platform,
        cg_image: &CgImage,
        scale: f64,
        orientation: UiImageOrientation,
    ) -> UiImage {
        let _ = (cg_image, scale, orientation);
        platform.never()
    }

    /// `UIKit.UIImage.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// `UIKit.UIImage.cgImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgImage"))]
    pub fn cg_image(&self) -> Option<CgImage> {
        match self.absent {}
    }

    /// `UIKit.UIImage.imageOrientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageOrientation"))]
    pub fn image_orientation(&self) -> UiImageOrientation {
        match self.absent {}
    }

    /// `UIKit.UIImage.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scale"))]
    pub fn scale(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIImage.isSymbolImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSymbolImage"))]
    pub fn is_symbol_image(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIImage.animatedImageNamed(_:duration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "animatedImageNamed(_:duration:)")
    )]
    pub fn animated_image_named(platform: Platform, name: &str, duration: f64) -> Option<UiImage> {
        let _ = (name, duration);
        platform.never()
    }
}

impl UiImage {
    /// `UIKit.UIImage.animatedResizableImageNamed(_:capInsets:duration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "animatedResizableImageNamed(_:capInsets:duration:)")
    )]
    pub fn animated_resizable_image_named_cap_insets_duration(
        platform: Platform,
        name: &str,
        cap_insets: &UiEdgeInsets,
        duration: f64,
    ) -> Option<UiImage> {
        let _ = (name, cap_insets, duration);
        platform.never()
    }

    /// `UIKit.UIImage.animatedResizableImageNamed(_:capInsets:resizingMode:duration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "animatedResizableImageNamed(_:capInsets:resizingMode:duration:)"
        )
    )]
    pub fn animated_resizable_image_named_cap_insets_resizing_mode_duration(
        platform: Platform,
        name: &str,
        cap_insets: &UiEdgeInsets,
        resizing_mode: UiImageResizingMode,
        duration: f64,
    ) -> Option<UiImage> {
        let _ = (name, cap_insets, resizing_mode, duration);
        platform.never()
    }

    /// `UIKit.UIImage.animatedImage(with:duration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "animatedImage(with:duration:)")
    )]
    pub fn animated_image(
        platform: Platform,
        images: &[&UiImage],
        duration: f64,
    ) -> Option<UiImage> {
        let _ = (images, duration);
        platform.never()
    }

    /// `UIKit.UIImage.images`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "images"))]
    pub fn images(&self) -> Option<Vec<UiImage>> {
        match self.absent {}
    }

    /// `UIKit.UIImage.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// `UIKit.UIImage.draw(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(at:)"))]
    pub fn draw_at(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UIImage.draw(at:blendMode:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(at:blendMode:alpha:)"))]
    pub fn draw_at_blend_mode_alpha(&self, point: CgPoint, blend_mode: CgBlendMode, alpha: f64) {
        let _ = (point, blend_mode, alpha);
        match self.absent {}
    }

    /// `UIKit.UIImage.draw(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(in:)"))]
    pub fn draw_in(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `UIKit.UIImage.draw(in:blendMode:alpha:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(in:blendMode:alpha:)"))]
    pub fn draw_in_blend_mode_alpha(&self, rect: CgRect, blend_mode: CgBlendMode, alpha: f64) {
        let _ = (rect, blend_mode, alpha);
        match self.absent {}
    }

    /// `UIKit.UIImage.drawAsPattern(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawAsPattern(in:)"))]
    pub fn draw_as_pattern(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }
}
