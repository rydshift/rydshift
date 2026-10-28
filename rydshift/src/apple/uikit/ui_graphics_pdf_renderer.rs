// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIGraphicsPDFRenderer`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIGraphicsPDFRenderer"))]
pub struct UiGraphicsPdfRenderer {
    pub(crate) absent: Absent,
}

impl Clone for UiGraphicsPdfRenderer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGraphicsPdfRenderer {
    /// The value as a `UIKit.UIGraphicsRenderer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_graphics_renderer(&self) -> UiGraphicsRenderer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIGraphicsPDFRenderer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGraphicsPdfRenderer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGraphicsPdfRenderer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiGraphicsPdfRenderer {
    /// `UIKit.UIGraphicsPDFRenderer.init(bounds:format:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(bounds:format:)"))]
    pub fn with_bounds_format(
        platform: Platform,
        bounds: CgRect,
        format: &UiGraphicsPdfRendererFormat,
    ) -> UiGraphicsPdfRenderer {
        let _ = (bounds, format);
        platform.never()
    }

    /// `UIKit.UIGraphicsPDFRenderer.writePDF(to:withActions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writePDF(to:withActions:)", throws, callback = "during")
    )]
    pub fn write_pdf(
        &self,
        url: &Url,
        actions: Box<dyn FnMut(UiGraphicsPdfRendererContext)>,
    ) -> Result<(), Error> {
        let _ = (url, actions);
        match self.absent {}
    }

    /// `UIKit.UIGraphicsPDFRenderer.pdfData(actions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "pdfData(actions:)", callback = "during")
    )]
    pub fn pdf_data(&self, actions: Box<dyn FnMut(UiGraphicsPdfRendererContext)>) -> Vec<u8> {
        let _ = actions;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsPDFRenderer.init(bounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(bounds:)"))]
    pub fn with_bounds(platform: Platform, bounds: CgRect) -> UiGraphicsPdfRenderer {
        let _ = bounds;
        platform.never()
    }

    /// `UIKit.UIGraphicsPDFRenderer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiGraphicsPdfRenderer {
        platform.never()
    }
}

/// `UIKit.UIGraphicsPDFRendererContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGraphicsPDFRendererContext")
)]
pub struct UiGraphicsPdfRendererContext {
    pub(crate) absent: Absent,
}

impl Clone for UiGraphicsPdfRendererContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGraphicsPdfRendererContext {
    /// The value as a `UIKit.UIGraphicsRendererContext`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_graphics_renderer_context(&self) -> UiGraphicsRendererContext {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIGraphicsPDFRendererContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGraphicsPdfRendererContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGraphicsPdfRendererContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
