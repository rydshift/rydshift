// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `EXT_disjoint_timer_query_webgl2`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.EXT_disjoint_timer_query_webgl2`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ExtDisjointTimerQueryWebgl2 {
    _detected: (),
}

impl ExtDisjointTimerQueryWebgl2 {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "EXT_disjoint_timer_query_webgl2")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EXT_float_blend`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EXT_float_blend`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ExtFloatBlend {
    _detected: (),
}

impl ExtFloatBlend {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "EXT_float_blend"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EXT_frag_depth`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EXT_frag_depth`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ExtFragDepth {
    _detected: (),
}

impl ExtFragDepth {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "EXT_frag_depth"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EXT_texture_compression_bptc`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EXT_texture_compression_bptc`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ExtTextureCompressionBptc {
    _detected: (),
}

impl ExtTextureCompressionBptc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "EXT_texture_compression_bptc")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EXT_texture_compression_rgtc`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.EXT_texture_compression_rgtc`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ExtTextureCompressionRgtc {
    _detected: (),
}

impl ExtTextureCompressionRgtc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_global = "EXT_texture_compression_rgtc")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `EXT_texture_norm16`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.EXT_texture_norm16`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ExtTextureNorm16 {
    _detected: (),
}

impl ExtTextureNorm16 {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_global = "EXT_texture_norm16"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Blob.textStream`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Blob.textStream`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BlobTextStream {
    _detected: (),
}

impl BlobTextStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Blob.textStream"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Blob.bytes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Blob.bytes`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BlobBytes {
    _detected: (),
}

impl BlobBytes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Blob.bytes"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `File.webkitRelativePath`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.File.webkitRelativePath`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FileWebkitRelativePath {
    _detected: (),
}

impl FileWebkitRelativePath {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "File.webkitRelativePath")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IDBFactory.databases`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.IDBFactory.databases`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IdbFactoryDatabases {
    _detected: (),
}

impl IdbFactoryDatabases {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "IDBFactory.databases"))]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IDBObjectStore.getAllRecords`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IDBObjectStore.getAllRecords`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct IdbObjectStoreGetAllRecords {
    _detected: (),
}

impl IdbObjectStoreGetAllRecords {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "IDBObjectStore.getAllRecords")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
