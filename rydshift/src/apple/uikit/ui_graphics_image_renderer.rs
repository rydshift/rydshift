// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIGraphicsImageRenderer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGraphicsImageRenderer")
)]
pub struct UiGraphicsImageRenderer {
    pub(crate) absent: Absent,
}

impl Clone for UiGraphicsImageRenderer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGraphicsImageRenderer {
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

    /// The value, where `object` is a `UIKit.UIGraphicsImageRenderer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGraphicsImageRenderer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGraphicsImageRenderer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiGraphicsImageRenderer {
    /// `UIKit.UIGraphicsImageRenderer.init(size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(size:)"))]
    pub fn with_size(platform: Platform, size: CgSize) -> UiGraphicsImageRenderer {
        let _ = size;
        platform.never()
    }

    /// `UIKit.UIGraphicsImageRenderer.init(size:format:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(size:format:)"))]
    pub fn with_size_format(
        platform: Platform,
        size: CgSize,
        format: &UiGraphicsImageRendererFormat,
    ) -> UiGraphicsImageRenderer {
        let _ = (size, format);
        platform.never()
    }

    /// `UIKit.UIGraphicsImageRenderer.init(bounds:format:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(bounds:format:)"))]
    pub fn with_bounds_format(
        platform: Platform,
        bounds: CgRect,
        format: &UiGraphicsImageRendererFormat,
    ) -> UiGraphicsImageRenderer {
        let _ = (bounds, format);
        platform.never()
    }

    /// `UIKit.UIGraphicsImageRenderer.image(actions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "image(actions:)", callback = "during")
    )]
    pub fn image(&self, actions: Box<dyn FnMut(UiGraphicsImageRendererContext)>) -> UiImage {
        let _ = actions;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRenderer.pngData(actions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "pngData(actions:)", callback = "during")
    )]
    pub fn png_data(&self, actions: Box<dyn FnMut(UiGraphicsImageRendererContext)>) -> Vec<u8> {
        let _ = actions;
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRenderer.jpegData(withCompressionQuality:actions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "jpegData(withCompressionQuality:actions:)",
            callback = "during"
        )
    )]
    pub fn jpeg_data(
        &self,
        compression_quality: f64,
        actions: Box<dyn FnMut(UiGraphicsImageRendererContext)>,
    ) -> Vec<u8> {
        let _ = (compression_quality, actions);
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRenderer.init(bounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(bounds:)"))]
    pub fn with_bounds(platform: Platform, bounds: CgRect) -> UiGraphicsImageRenderer {
        let _ = bounds;
        platform.never()
    }

    /// `UIKit.UIGraphicsImageRenderer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiGraphicsImageRenderer {
        platform.never()
    }
}

/// `UIKit.UIGraphicsImageRendererContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGraphicsImageRendererContext")
)]
pub struct UiGraphicsImageRendererContext {
    pub(crate) absent: Absent,
}

impl Clone for UiGraphicsImageRendererContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGraphicsImageRendererContext {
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

    /// The value, where `object` is a `UIKit.UIGraphicsImageRendererContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGraphicsImageRendererContext> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGraphicsImageRendererContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiGraphicsImageRendererContext {
    /// `UIKit.UIGraphicsImageRendererContext.currentImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentImage"))]
    pub fn current_image(&self) -> UiImage {
        match self.absent {}
    }

    /// `UIKit.UIGraphicsImageRendererContext.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiGraphicsImageRendererContext {
        platform.never()
    }
}

/// `UIKit.UIGraphicsImageRendererFormat`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIGraphicsImageRendererFormat")
)]
pub struct UiGraphicsImageRendererFormat {
    pub(crate) absent: Absent,
}

impl Clone for UiGraphicsImageRendererFormat {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiGraphicsImageRendererFormat {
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

    /// The value, where `object` is a `UIKit.UIGraphicsImageRendererFormat`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiGraphicsImageRendererFormat> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiGraphicsImageRendererFormat) -> bool {
        let _ = other;
        match self.absent {}
    }
}
