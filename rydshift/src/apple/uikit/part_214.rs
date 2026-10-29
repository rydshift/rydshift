// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiGraphicsRenderer {
    /// `UIKit.UIGraphicsRenderer.context(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "context(with:)"))]
    pub fn context(platform: Platform, format: &UiGraphicsRendererFormat) -> Option<CgContext> {
        let _ = format;
        platform.never()
    }

    /// `UIKit.UIGraphicsRenderer.prepare(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "prepare(_:with:)"))]
    pub fn prepare(
        platform: Platform,
        context: &CgContext,
        renderer_context: &UiGraphicsRendererContext,
    ) {
        let _ = (context, renderer_context);
        platform.never()
    }

    /// `UIKit.UIGraphicsRenderer.init(bounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(bounds:)"))]
    pub fn with_bounds(platform: Platform, bounds: CgRect) -> UiGraphicsRenderer {
        let _ = bounds;
        platform.never()
    }

    /// `UIKit.UIGraphicsRenderer.init(bounds:format:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(bounds:format:)"))]
    pub fn with_bounds_format(
        platform: Platform,
        bounds: CgRect,
        format: &UiGraphicsRendererFormat,
    ) -> UiGraphicsRenderer {
        let _ = (bounds, format);
        platform.never()
    }

    /// `UIKit.UIGraphicsRenderer.format`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "format"))]
    pub fn format(&self) -> UiGraphicsRendererFormat {
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRenderer.allowsImageOutput`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsImageOutput"))]
    pub fn allows_image_output(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRenderer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiGraphicsRenderer {
        platform.never()
    }
}

/// `UIKit.UIGraphicsRendererContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGraphicsRendererContext")
)]
pub struct UiGraphicsRendererContext {
    pub(crate) absent: Absent,
}

impl Clone for UiGraphicsRendererContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGraphicsRendererContext {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIGraphicsRendererContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGraphicsRendererContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGraphicsRendererContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiGraphicsRendererContext {
    /// `UIKit.UIGraphicsRendererContext.cgContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgContext"))]
    pub fn cg_context(&self) -> CgContext {
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererContext.format`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "format"))]
    pub fn format(&self) -> UiGraphicsRendererFormat {
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererContext.fill(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fill(_:)"))]
    pub fn fill(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererContext.fill(_:blendMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fill(_:blendMode:)"))]
    pub fn fill_blend_mode(&self, rect: CgRect, blend_mode: CgBlendMode) {
        let _ = (rect, blend_mode);
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererContext.stroke(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stroke(_:)"))]
    pub fn stroke(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererContext.stroke(_:blendMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stroke(_:blendMode:)"))]
    pub fn stroke_blend_mode(&self, rect: CgRect, blend_mode: CgBlendMode) {
        let _ = (rect, blend_mode);
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererContext.clip(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clip(to:)"))]
    pub fn clip(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiGraphicsRendererContext {
        platform.never()
    }
}

/// `UIKit.UIGraphicsRendererFormat`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGraphicsRendererFormat")
)]
pub struct UiGraphicsRendererFormat {
    pub(crate) absent: Absent,
}

impl Clone for UiGraphicsRendererFormat {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGraphicsRendererFormat {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIGraphicsRendererFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGraphicsRendererFormat> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGraphicsRendererFormat) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiGraphicsRendererFormat {
    /// `UIKit.UIGraphicsRendererFormat.default()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "default()"))]
    pub fn default(platform: Platform) -> UiGraphicsRendererFormat {
        platform.never()
    }

    /// `UIKit.UIGraphicsRendererFormat.preferred()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "preferred()"))]
    pub fn preferred(platform: Platform) -> UiGraphicsRendererFormat {
        platform.never()
    }

    /// `UIKit.UIGraphicsRendererFormat.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIGraphicsRendererFormat.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiGraphicsRendererFormat {
        platform.never()
    }
}
