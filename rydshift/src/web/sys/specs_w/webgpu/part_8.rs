// What `webgpu` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl GpuBuffer {
    /// `GPUBuffer.size`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer.size`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "size"))]
    pub fn size(&self) -> u64 {
        match self.absent {}
    }

    /// `GPUBuffer.usage`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer.usage`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "usage"))]
    pub fn usage(&self) -> u32 {
        match self.absent {}
    }

    /// `GPUBuffer.mapState`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer.mapState`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "mapState"))]
    pub fn map_state(&self) -> GpuBufferMapState {
        match self.absent {}
    }

    /// `GPUBuffer.mapAsync`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer.mapAsync`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "mapAsync", throws, promise))]
    pub fn map_async(&self, mode: u32) -> Promised<Result<(), JsError>> {
        let _ = mode;
        match self.absent {}
    }

    /// `GPUBuffer.mapAsync`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer.mapAsync`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "mapAsync", throws, promise))]
    pub fn map_async_with_offset(&self, mode: u32, offset: u64) -> Promised<Result<(), JsError>> {
        let _ = (mode, offset);
        match self.absent {}
    }

    /// `GPUBuffer.mapAsync`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer.mapAsync`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "mapAsync", throws, promise))]
    pub fn map_async_with_offset_and_size(
        &self,
        mode: u32,
        offset: u64,
        size: u64,
    ) -> Promised<Result<(), JsError>> {
        let _ = (mode, offset, size);
        match self.absent {}
    }

    /// `GPUBuffer.getMappedRange`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer.getMappedRange`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getMappedRange", throws))]
    pub fn get_mapped_range(&self) -> Result<Vec<u8>, JsError> {
        match self.absent {}
    }

    /// `GPUBuffer.getMappedRange`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer.getMappedRange`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getMappedRange", throws))]
    pub fn get_mapped_range_with_offset(&self, offset: u64) -> Result<Vec<u8>, JsError> {
        let _ = offset;
        match self.absent {}
    }

    /// `GPUBuffer.getMappedRange`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer.getMappedRange`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getMappedRange", throws))]
    pub fn get_mapped_range_with_offset_and_size(
        &self,
        offset: u64,
        size: u64,
    ) -> Result<Vec<u8>, JsError> {
        let _ = (offset, size);
        match self.absent {}
    }

    /// `GPUBuffer.unmap`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer.unmap`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "unmap"))]
    pub fn unmap(&self) {
        match self.absent {}
    }
}

impl GpuBuffer {
    /// `GPUBuffer.destroy`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer.destroy`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "destroy"))]
    pub fn destroy(&self) {
        match self.absent {}
    }

    /// `GPUBuffer.label`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// `GPUBuffer.label`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUBuffer.label`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "label"))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }
}

/// `GPUTexture`: [MDN](https://developer.mozilla.org/docs/Web/API/GPUTexture).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.GPUTexture`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "GPUTexture"))]
pub struct GpuTexture {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for GpuTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for GpuTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for GpuTexture {}

impl Handle for GpuTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for GpuTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "GPUTexture"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
