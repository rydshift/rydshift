// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsValue {
    /// `Foundation.NSValue.cgSizeValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "cgSizeValue", module = "UIKit")
    )]
    pub fn cg_size_value(&self) -> CgSize {
        match self.absent {}
    }

    /// `Foundation.NSValue.cgRectValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "cgRectValue", module = "UIKit")
    )]
    pub fn cg_rect_value(&self) -> CgRect {
        match self.absent {}
    }

    /// `Foundation.NSValue.cgAffineTransformValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "cgAffineTransformValue", module = "UIKit")
    )]
    pub fn cg_affine_transform_value(&self) -> CgAffineTransform {
        match self.absent {}
    }

    /// `Foundation.NSValue.uiEdgeInsetsValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "uiEdgeInsetsValue", module = "UIKit")
    )]
    pub fn ui_edge_insets_value(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// `Foundation.NSValue.directionalEdgeInsetsValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "directionalEdgeInsetsValue", module = "UIKit")
    )]
    pub fn directional_edge_insets_value(&self) -> NsDirectionalEdgeInsets {
        match self.absent {}
    }

    /// `Foundation.NSValue.uiOffsetValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "uiOffsetValue", module = "UIKit")
    )]
    pub fn ui_offset_value(&self) -> UiOffset {
        match self.absent {}
    }
}

impl RunLoopMode {
    /// `Foundation.RunLoop.Mode.tracking`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "tracking", module = "UIKit")
    )]
    pub fn tracking(platform: Platform) -> RunLoopMode {
        platform.never()
    }
}

/// `UIKit.UIGraphicsAddPDFContextDestinationAtPoint(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIGraphicsAddPDFContextDestinationAtPoint(_:_:)")
)]
pub fn ui_graphics_add_pdf_context_destination_at_point(
    platform: Platform,
    name: &str,
    point: CgPoint,
) {
    let _ = (name, point);
    platform.never()
}

/// `UIKit.UIGraphicsBeginPDFPage()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIGraphicsBeginPDFPage()")
)]
pub fn ui_graphics_begin_pdf_page(platform: Platform) {
    platform.never()
}

/// `UIKit.UIGraphicsEndPDFContext()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIGraphicsEndPDFContext()")
)]
pub fn ui_graphics_end_pdf_context(platform: Platform) {
    platform.never()
}

/// `UIKit.UIGraphicsGetCurrentContext()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIGraphicsGetCurrentContext()")
)]
pub fn ui_graphics_get_current_context(platform: Platform) -> Option<CgContext> {
    platform.never()
}

/// `UIKit.UIGraphicsGetPDFContextBounds()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIGraphicsGetPDFContextBounds()")
)]
pub fn ui_graphics_get_pdf_context_bounds(platform: Platform) -> CgRect {
    platform.never()
}

/// `UIKit.UIGraphicsPopContext()`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIGraphicsPopContext()")
)]
pub fn ui_graphics_pop_context(platform: Platform) {
    platform.never()
}

/// `UIKit.UIGraphicsPushContext(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIGraphicsPushContext(_:)")
)]
pub fn ui_graphics_push_context(platform: Platform, context: &CgContext) {
    let _ = context;
    platform.never()
}

/// `UIKit.UIGraphicsSetPDFContextDestinationForRect(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIGraphicsSetPDFContextDestinationForRect(_:_:)")
)]
pub fn ui_graphics_set_pdf_context_destination_for_rect(
    platform: Platform,
    name: &str,
    rect: CgRect,
) {
    let _ = (name, rect);
    platform.never()
}

/// `UIKit.UIGraphicsSetPDFContextURLForRect(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIGraphicsSetPDFContextURLForRect(_:_:)")
)]
pub fn ui_graphics_set_pdf_context_url_for_rect(platform: Platform, url: &Url, rect: CgRect) {
    let _ = (url, rect);
    platform.never()
}

/// `UIKit.UIRectClip(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "UIKit.UIRectClip(_:)"))]
pub fn ui_rect_clip(platform: Platform, rect: CgRect) {
    let _ = rect;
    platform.never()
}

/// `UIKit.UIRectFill(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "UIKit.UIRectFill(_:)"))]
pub fn ui_rect_fill(platform: Platform, rect: CgRect) {
    let _ = rect;
    platform.never()
}

/// `UIKit.UIRectFillUsingBlendMode(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIRectFillUsingBlendMode(_:_:)")
)]
pub fn ui_rect_fill_using_blend_mode(platform: Platform, rect: CgRect, blend_mode: CgBlendMode) {
    let _ = (rect, blend_mode);
    platform.never()
}

/// `UIKit.UIRectFrame(_:)`.
#[cfg_attr(rydshift, rydshift_tool::apple(function = "UIKit.UIRectFrame(_:)"))]
pub fn ui_rect_frame(platform: Platform, rect: CgRect) {
    let _ = rect;
    platform.never()
}

/// `UIKit.UIRectFrameUsingBlendMode(_:_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIRectFrameUsingBlendMode(_:_:)")
)]
pub fn ui_rect_frame_using_blend_mode(platform: Platform, rect: CgRect, blend_mode: CgBlendMode) {
    let _ = (rect, blend_mode);
    platform.never()
}

/// `UIKit.UIVideoAtPathIsCompatibleWithSavedPhotosAlbum(_:)`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(function = "UIKit.UIVideoAtPathIsCompatibleWithSavedPhotosAlbum(_:)")
)]
pub fn ui_video_at_path_is_compatible_with_saved_photos_album(
    platform: Platform,
    video_path: &str,
) -> bool {
    let _ = video_path;
    platform.never()
}
