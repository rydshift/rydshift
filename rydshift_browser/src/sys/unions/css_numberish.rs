// The unions of the platform's types the bindings take and give.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// One of the platform's types the union `CssNumberish` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum CssNumberish {
    #[cfg_attr(rydshift, rydshift::host(type_of = "number"))]
    Double(f64),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CSSNumericValue"))]
    CssNumericValue(CssNumericValue),
}

impl From<f64> for CssNumberish {
    fn from(value: f64) -> Self {
        CssNumberish::Double(value)
    }
}

impl From<CssNumericValue> for CssNumberish {
    fn from(value: CssNumericValue) -> Self {
        CssNumberish::CssNumericValue(value)
    }
}

/// One of the platform's types the union `IdbObjectStoreOrIdbIndexOrIdbCursor` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum IdbObjectStoreOrIdbIndexOrIdbCursor {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "IDBObjectStore"))]
    IdbObjectStore(IdbObjectStore),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "IDBIndex"))]
    IdbIndex(IdbIndex),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "IDBCursor"))]
    IdbCursor(IdbCursor),
}

impl From<IdbObjectStore> for IdbObjectStoreOrIdbIndexOrIdbCursor {
    fn from(value: IdbObjectStore) -> Self {
        IdbObjectStoreOrIdbIndexOrIdbCursor::IdbObjectStore(value)
    }
}

impl From<IdbIndex> for IdbObjectStoreOrIdbIndexOrIdbCursor {
    fn from(value: IdbIndex) -> Self {
        IdbObjectStoreOrIdbIndexOrIdbCursor::IdbIndex(value)
    }
}

impl From<IdbCursor> for IdbObjectStoreOrIdbIndexOrIdbCursor {
    fn from(value: IdbCursor) -> Self {
        IdbObjectStoreOrIdbIndexOrIdbCursor::IdbCursor(value)
    }
}

/// One of the platform's types the union `StringOrStringSequence` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum StringOrStringSequence {
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    StringSequence(Vec<String>),
}

impl From<String> for StringOrStringSequence {
    fn from(value: String) -> Self {
        StringOrStringSequence::String(value)
    }
}

impl From<&str> for StringOrStringSequence {
    fn from(value: &str) -> Self {
        StringOrStringSequence::String(value.to_string())
    }
}

impl From<Vec<String>> for StringOrStringSequence {
    fn from(value: Vec<String>) -> Self {
        StringOrStringSequence::StringSequence(value)
    }
}

/// One of the platform's types the union `IdbObjectStoreOrIdbIndex` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum IdbObjectStoreOrIdbIndex {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "IDBObjectStore"))]
    IdbObjectStore(IdbObjectStore),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "IDBIndex"))]
    IdbIndex(IdbIndex),
}

impl From<IdbObjectStore> for IdbObjectStoreOrIdbIndex {
    fn from(value: IdbObjectStore) -> Self {
        IdbObjectStoreOrIdbIndex::IdbObjectStore(value)
    }
}

impl From<IdbIndex> for IdbObjectStoreOrIdbIndex {
    fn from(value: IdbIndex) -> Self {
        IdbObjectStoreOrIdbIndex::IdbIndex(value)
    }
}

/// One of the platform's types the union `FileSystemWriteChunkType` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum FileSystemWriteChunkType {
    BufferSource(Vec<u8>),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Blob"))]
    Blob(Blob),
    #[cfg_attr(rydshift, rydshift::host(type_of = "string"))]
    String(String),
    WriteParams(Box<WriteParams>),
}

impl From<Vec<u8>> for FileSystemWriteChunkType {
    fn from(value: Vec<u8>) -> Self {
        FileSystemWriteChunkType::BufferSource(value)
    }
}

impl From<Blob> for FileSystemWriteChunkType {
    fn from(value: Blob) -> Self {
        FileSystemWriteChunkType::Blob(value)
    }
}

impl From<String> for FileSystemWriteChunkType {
    fn from(value: String) -> Self {
        FileSystemWriteChunkType::String(value)
    }
}

impl From<&str> for FileSystemWriteChunkType {
    fn from(value: &str) -> Self {
        FileSystemWriteChunkType::String(value.to_string())
    }
}

impl From<WriteParams> for FileSystemWriteChunkType {
    fn from(value: WriteParams) -> Self {
        FileSystemWriteChunkType::WriteParams(Box::new(value))
    }
}

/// One of the platform's types the union `RotationMatrixType` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum RotationMatrixType {
    Float32Array(JsValue),
    Float64Array(JsValue),
    #[cfg_attr(rydshift, rydshift::host(instance_of = "DOMMatrix"))]
    DomMatrix(DomMatrix),
}

impl From<DomMatrix> for RotationMatrixType {
    fn from(value: DomMatrix) -> Self {
        RotationMatrixType::DomMatrix(value)
    }
}

/// One of the platform's types the union `GpuExtent3D` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum GpuExtent3D {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    GpuIntegerCoordinateSequence(Vec<u32>),
    GpuExtent3DDict(Box<GpuExtent3DDict>),
}

impl From<Vec<u32>> for GpuExtent3D {
    fn from(value: Vec<u32>) -> Self {
        GpuExtent3D::GpuIntegerCoordinateSequence(value)
    }
}

impl From<GpuExtent3DDict> for GpuExtent3D {
    fn from(value: GpuExtent3DDict) -> Self {
        GpuExtent3D::GpuExtent3DDict(Box::new(value))
    }
}

/// One of the platform's types the union `GpuColor` holds.
#[cfg_attr(rydshift, rydshift::host(union))]
#[derive(Clone)]
pub enum GpuColor {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "Array"))]
    DoubleSequence(Vec<f64>),
    GpuColorDict(Box<GpuColorDict>),
}

impl From<Vec<f64>> for GpuColor {
    fn from(value: Vec<f64>) -> Self {
        GpuColor::DoubleSequence(value)
    }
}

impl From<GpuColorDict> for GpuColor {
    fn from(value: GpuColorDict) -> Self {
        GpuColor::GpuColorDict(Box::new(value))
    }
}
