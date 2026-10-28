// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiGraphicsPdfRendererContext {
    /// `UIKit.UIGraphicsPDFRendererContext.pdfContextBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pdfContextBounds"))]
    pub fn pdf_context_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIGraphicsPDFRendererContext.beginPage()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginPage()"))]
    pub fn begin_page(&self) {
        match self.absent {}
    }

    /// `UIKit.UIGraphicsPDFRendererContext.setURL(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setURL(_:for:)"))]
    pub fn set_url(&self, url: &Url, rect: CgRect) {
        let _ = (url, rect);
        match self.absent {}
    }

    /// `UIKit.UIGraphicsPDFRendererContext.addDestination(withName:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addDestination(withName:at:)")
    )]
    pub fn add_destination(&self, name: &str, point: CgPoint) {
        let _ = (name, point);
        match self.absent {}
    }

    /// `UIKit.UIGraphicsPDFRendererContext.setDestinationWithName(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDestinationWithName(_:for:)")
    )]
    pub fn set_destination_with_name(&self, name: &str, rect: CgRect) {
        let _ = (name, rect);
        match self.absent {}
    }

    /// `UIKit.UIGraphicsPDFRendererContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiGraphicsPdfRendererContext {
        platform.never()
    }
}

/// `UIKit.UIGraphicsPDFRendererFormat`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGraphicsPDFRendererFormat")
)]
pub struct UiGraphicsPdfRendererFormat {
    pub(crate) absent: Absent,
}

impl Clone for UiGraphicsPdfRendererFormat {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGraphicsPdfRendererFormat {
    /// The value as a `UIKit.UIGraphicsRendererFormat`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_graphics_renderer_format(&self) -> UiGraphicsRendererFormat {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIGraphicsPDFRendererFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGraphicsPdfRendererFormat> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGraphicsPdfRendererFormat) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiGraphicsPdfRendererFormat {
    /// `UIKit.UIGraphicsPDFRendererFormat.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiGraphicsPdfRendererFormat {
        platform.never()
    }
}

/// `UIKit.UIGraphicsRenderer`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIGraphicsRenderer"))]
pub struct UiGraphicsRenderer {
    pub(crate) absent: Absent,
}

impl Clone for UiGraphicsRenderer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGraphicsRenderer {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIGraphicsRenderer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGraphicsRenderer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGraphicsRenderer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
