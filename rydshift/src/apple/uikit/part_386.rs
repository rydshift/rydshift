// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsValue {
    /// `Foundation.NSValue.init(cgPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(cgPoint:)", module = "UIKit")
    )]
    pub fn with_cg_point(platform: Platform, point: CgPoint) -> NsValue {
        let _ = point;
        platform.never()
    }

    /// `Foundation.NSValue.init(cgVector:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(cgVector:)", module = "UIKit")
    )]
    pub fn with_cg_vector(platform: Platform, vector: CgVector) -> NsValue {
        let _ = vector;
        platform.never()
    }

    /// `Foundation.NSValue.init(cgSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(cgSize:)", module = "UIKit")
    )]
    pub fn with_cg_size(platform: Platform, size: CgSize) -> NsValue {
        let _ = size;
        platform.never()
    }

    /// `Foundation.NSValue.init(cgRect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(cgRect:)", module = "UIKit")
    )]
    pub fn with_cg_rect(platform: Platform, rect: CgRect) -> NsValue {
        let _ = rect;
        platform.never()
    }

    /// `Foundation.NSValue.init(cgAffineTransform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(cgAffineTransform:)", module = "UIKit")
    )]
    pub fn with_cg_affine_transform(platform: Platform, transform: CgAffineTransform) -> NsValue {
        let _ = transform;
        platform.never()
    }

    /// `Foundation.NSValue.init(uiEdgeInsets:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(uiEdgeInsets:)", module = "UIKit")
    )]
    pub fn with_ui_edge_insets(platform: Platform, insets: &UiEdgeInsets) -> NsValue {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSValue.init(directionalEdgeInsets:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(directionalEdgeInsets:)", module = "UIKit")
    )]
    pub fn with_directional_edge_insets(
        platform: Platform,
        insets: &NsDirectionalEdgeInsets,
    ) -> NsValue {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSValue.init(uiOffset:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(uiOffset:)", module = "UIKit")
    )]
    pub fn with_ui_offset(platform: Platform, insets: &UiOffset) -> NsValue {
        let _ = insets;
        platform.never()
    }

    /// `Foundation.NSValue.cgPointValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "cgPointValue", module = "UIKit")
    )]
    pub fn cg_point_value(&self) -> CgPoint {
        match self.absent {}
    }

    /// `Foundation.NSValue.cgVectorValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "cgVectorValue", module = "UIKit")
    )]
    pub fn cg_vector_value(&self) -> CgVector {
        match self.absent {}
    }
}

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
