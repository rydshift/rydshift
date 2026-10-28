// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiImage {
    /// `UIKit.UIImage.resizableImage(withCapInsets:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "resizableImage(withCapInsets:)")
    )]
    pub fn resizable_image_with_cap_insets(&self, cap_insets: &UiEdgeInsets) -> UiImage {
        let _ = cap_insets;
        match self.absent {}
    }

    /// `UIKit.UIImage.resizableImage(withCapInsets:resizingMode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "resizableImage(withCapInsets:resizingMode:)")
    )]
    pub fn resizable_image_with_cap_insets_resizing_mode(
        &self,
        cap_insets: &UiEdgeInsets,
        resizing_mode: UiImageResizingMode,
    ) -> UiImage {
        let _ = (cap_insets, resizing_mode);
        match self.absent {}
    }

    /// `UIKit.UIImage.capInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "capInsets"))]
    pub fn cap_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// `UIKit.UIImage.resizingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resizingMode"))]
    pub fn resizing_mode(&self) -> UiImageResizingMode {
        match self.absent {}
    }

    /// `UIKit.UIImage.withAlignmentRectInsets(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withAlignmentRectInsets(_:)"))]
    pub fn with_alignment_rect_insets(&self, alignment_insets: &UiEdgeInsets) -> UiImage {
        let _ = alignment_insets;
        match self.absent {}
    }

    /// `UIKit.UIImage.alignmentRectInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignmentRectInsets"))]
    pub fn alignment_rect_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// `UIKit.UIImage.withRenderingMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withRenderingMode(_:)"))]
    pub fn with_rendering_mode(&self, rendering_mode: UiImageRenderingMode) -> UiImage {
        let _ = rendering_mode;
        match self.absent {}
    }

    /// `UIKit.UIImage.renderingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "renderingMode"))]
    pub fn rendering_mode(&self) -> UiImageRenderingMode {
        match self.absent {}
    }

    /// `UIKit.UIImage.imageRendererFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageRendererFormat"))]
    pub fn image_renderer_format(&self) -> UiGraphicsImageRendererFormat {
        match self.absent {}
    }

    /// `UIKit.UIImage.traitCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitCollection"))]
    pub fn trait_collection(&self) -> UiTraitCollection {
        match self.absent {}
    }
}

impl UiImage {
    /// `UIKit.UIImage.imageAsset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageAsset"))]
    pub fn image_asset(&self) -> Option<UiImageAsset> {
        match self.absent {}
    }

    /// `UIKit.UIImage.imageFlippedForRightToLeftLayoutDirection()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "imageFlippedForRightToLeftLayoutDirection()")
    )]
    pub fn image_flipped_for_right_to_left_layout_direction(&self) -> UiImage {
        match self.absent {}
    }

    /// `UIKit.UIImage.flipsForRightToLeftLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "flipsForRightToLeftLayoutDirection")
    )]
    pub fn flips_for_right_to_left_layout_direction(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIImage.withHorizontallyFlippedOrientation()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "withHorizontallyFlippedOrientation()")
    )]
    pub fn with_horizontally_flipped_orientation(&self) -> UiImage {
        match self.absent {}
    }

    /// `UIKit.UIImage.withBaselineOffset(fromBottom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "withBaselineOffset(fromBottom:)")
    )]
    pub fn with_baseline_offset(&self, baseline_offset: f64) -> UiImage {
        let _ = baseline_offset;
        match self.absent {}
    }

    /// `UIKit.UIImage.imageWithoutBaseline()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "imageWithoutBaseline()"))]
    pub fn image_without_baseline(&self) -> UiImage {
        match self.absent {}
    }

    /// `UIKit.UIImage.configuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configuration"))]
    pub fn configuration(&self) -> Option<UiImageConfiguration> {
        match self.absent {}
    }

    /// `UIKit.UIImage.withConfiguration(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withConfiguration(_:)"))]
    pub fn with_configuration(&self, configuration: &UiImageConfiguration) -> UiImage {
        let _ = configuration;
        match self.absent {}
    }

    /// `UIKit.UIImage.symbolConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolConfiguration"))]
    pub fn symbol_configuration(&self) -> Option<UiImageSymbolConfiguration> {
        match self.absent {}
    }

    /// `UIKit.UIImage.applyingSymbolConfiguration(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "applyingSymbolConfiguration(_:)")
    )]
    pub fn applying_symbol_configuration(
        &self,
        configuration: &UiImageSymbolConfiguration,
    ) -> Option<UiImage> {
        let _ = configuration;
        match self.absent {}
    }
}

impl UiImage {
    /// `UIKit.UIImage.withTintColor(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "withTintColor(_:)"))]
    pub fn with_tint_color(&self, color: &UiColor) -> UiImage {
        let _ = color;
        match self.absent {}
    }

    /// `UIKit.UIImage.withTintColor(_:renderingMode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "withTintColor(_:renderingMode:)")
    )]
    pub fn with_tint_color_rendering_mode(
        &self,
        color: &UiColor,
        rendering_mode: UiImageRenderingMode,
    ) -> UiImage {
        let _ = (color, rendering_mode);
        match self.absent {}
    }

    /// `UIKit.UIImage.preparingForDisplay()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "preparingForDisplay()"))]
    pub fn preparing_for_display(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// `UIKit.UIImage.preparingThumbnail(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "preparingThumbnail(of:)"))]
    pub fn preparing_thumbnail(&self, size: CgSize) -> Option<UiImage> {
        let _ = size;
        match self.absent {}
    }

    /// `UIKit.UIImage.isHighDynamicRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighDynamicRange"))]
    pub fn is_high_dynamic_range(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIImage.imageRestrictedToStandardDynamicRange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "imageRestrictedToStandardDynamicRange()")
    )]
    pub fn image_restricted_to_standard_dynamic_range(&self) -> UiImage {
        match self.absent {}
    }

    /// `UIKit.UIImage.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<UiImage> {
        let _ = coder;
        platform.never()
    }

    /// `UIKit.UIImage.actions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "actions"))]
    pub fn actions(platform: Platform) -> UiImage {
        platform.never()
    }

    /// `UIKit.UIImage.add`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "add"))]
    pub fn add(platform: Platform) -> UiImage {
        platform.never()
    }

    /// `UIKit.UIImage.remove`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "remove"))]
    pub fn remove(platform: Platform) -> UiImage {
        platform.never()
    }
}
