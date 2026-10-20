// What `compression` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `CompressionStream`: [MDN](https://developer.mozilla.org/docs/Web/API/CompressionStream).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "CompressionStream"))]
pub struct CompressionStream {
    pub(in crate::sys) absent: Absent,
}

impl Clone for CompressionStream {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CompressionStream {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CompressionStream {}

impl Handle for CompressionStream {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CompressionStream {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CompressionStream"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CompressionStream {
    /// `new CompressionStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "CompressionStream", throws))]
    pub fn new(scope: &Global, format: CompressionFormat) -> Result<CompressionStream, JsError> {
        let _ = format;
        match scope.absent {}
    }
}

/// `DecompressionStream`: [MDN](https://developer.mozilla.org/docs/Web/API/DecompressionStream).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "DecompressionStream"))]
pub struct DecompressionStream {
    pub(in crate::sys) absent: Absent,
}

impl Clone for DecompressionStream {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for DecompressionStream {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for DecompressionStream {}

impl Handle for DecompressionStream {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for DecompressionStream {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "DecompressionStream"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl DecompressionStream {
    /// `new DecompressionStream(..)`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(constructor = "DecompressionStream", throws))]
    pub fn new(scope: &Global, format: CompressionFormat) -> Result<DecompressionStream, JsError> {
        let _ = format;
        match scope.absent {}
    }
}

/// The enumeration `CompressionFormat`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum CompressionFormat {
    #[cfg_attr(rydshift, rydshift::host(value = "deflate"))]
    Deflate,
    #[cfg_attr(rydshift, rydshift::host(value = "deflate-raw"))]
    DeflateRaw,
    #[cfg_attr(rydshift, rydshift::host(value = "gzip"))]
    Gzip,
}
