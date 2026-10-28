// What `shape-detection-api` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `BarcodeDetector`: [MDN](https://developer.mozilla.org/docs/Web/API/BarcodeDetector).
/// Shipped by Blink, not by every engine (browser-compat-data `api.BarcodeDetector`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "BarcodeDetector"))]
pub struct BarcodeDetector {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for BarcodeDetector {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for BarcodeDetector {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for BarcodeDetector {}

impl Handle for BarcodeDetector {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for BarcodeDetector {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "BarcodeDetector"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl BarcodeDetector {
    /// `new BarcodeDetector(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BarcodeDetector.BarcodeDetector`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "BarcodeDetector"))]
    pub fn new(
        scope: &Global,
        feature: crate::web::sys::features::BarcodeDetector,
    ) -> BarcodeDetector {
        let _ = feature;
        match scope.absent {}
    }

    /// `new BarcodeDetector(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BarcodeDetector.BarcodeDetector`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "BarcodeDetector"))]
    pub fn new_with_barcode_detector_options(
        scope: &Global,
        feature: crate::web::sys::features::BarcodeDetector,
        barcode_detector_options: &BarcodeDetectorOptions,
    ) -> BarcodeDetector {
        let _ = (feature, barcode_detector_options);
        match scope.absent {}
    }

    /// `BarcodeDetector.getSupportedFormats`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BarcodeDetector.getSupportedFormats_static`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(static_method = "BarcodeDetector.getSupportedFormats", promise)
    )]
    pub fn get_supported_formats(
        scope: &Global,
        feature: crate::web::sys::features::BarcodeDetector,
    ) -> Promised<Vec<BarcodeFormat>> {
        let _ = feature;
        match scope.absent {}
    }

    /// `BarcodeDetector.detect`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.BarcodeDetector.detect`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "detect", throws, promise))]
    pub fn detect(
        &self,
        image: ImageBitmapSource,
    ) -> Promised<Result<Vec<DetectedBarcode>, JsError>> {
        let _ = image;
        match self.absent {}
    }
}

/// The dictionary `BarcodeDetectorOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct BarcodeDetectorOptions {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "formats"))]
    pub formats: Option<Vec<BarcodeFormat>>,
}

/// The enumeration `BarcodeFormat`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum BarcodeFormat {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "aztec"))]
    Aztec,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "code_128"))]
    Code128,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "code_39"))]
    Code39,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "code_93"))]
    Code93,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "codabar"))]
    Codabar,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "data_matrix"))]
    DataMatrix,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "ean_13"))]
    Ean13,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "ean_8"))]
    Ean8,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "itf"))]
    Itf,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "pdf417"))]
    Pdf417,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "qr_code"))]
    QrCode,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "unknown"))]
    Unknown,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "upc_a"))]
    UpcA,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "upc_e"))]
    UpcE,
}

/// The dictionary `DetectedBarcode`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone)]
pub struct DetectedBarcode {
    #[cfg_attr(rydshift, rydshift_tool::web(member = "boundingBox"))]
    pub bounding_box: DomRectReadOnly,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "rawValue"))]
    pub raw_value: String,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "format"))]
    pub format: BarcodeFormat,
    #[cfg_attr(rydshift, rydshift_tool::web(member = "cornerPoints"))]
    pub corner_points: Vec<Point2D>,
}
