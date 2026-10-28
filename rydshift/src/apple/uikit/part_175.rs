// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiGraphicsImageRendererFormat {
    /// `UIKit.UIGraphicsImageRendererFormat.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scale"))]
    pub fn scale(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIGraphicsImageRendererFormat.scale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scale", set))]
    pub fn set_scale(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRendererFormat.opaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opaque"))]
    pub fn opaque(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIGraphicsImageRendererFormat.opaque`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opaque", set))]
    pub fn set_opaque(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRendererFormat.supportsHighDynamicRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsHighDynamicRange"))]
    pub fn supports_high_dynamic_range(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRendererFormat.preferredRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredRange"))]
    pub fn preferred_range(&self) -> UiGraphicsImageRendererFormatRange {
        match self.absent {}
    }

    /// Sets `UIKit.UIGraphicsImageRendererFormat.preferredRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredRange", set))]
    pub fn set_preferred_range(&self, value: UiGraphicsImageRendererFormatRange) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRendererFormat.init(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(for:)"))]
    pub fn with_for(
        platform: Platform,
        trait_collection: &UiTraitCollection,
    ) -> UiGraphicsImageRendererFormat {
        let _ = trait_collection;
        platform.never()
    }

    /// `UIKit.UIGraphicsImageRendererFormat.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiGraphicsImageRendererFormat {
        platform.never()
    }
}

/// `UIKit.UIGraphicsImageRendererFormat.Range`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIGraphicsImageRendererFormat.Range")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiGraphicsImageRendererFormatRange {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unspecified"))]
    Unspecified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "extended"))]
    Extended,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "standard"))]
    Standard,
}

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
