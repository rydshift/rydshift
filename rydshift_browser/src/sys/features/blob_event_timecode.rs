// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `BlobEvent.timecode`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.BlobEvent.timecode`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BlobEventTimecode {
    _detected: (),
}

impl BlobEventTimecode {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "BlobEvent.timecode"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLGeolocationElement`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.HTMLGeolocationElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlGeolocationElement {
    _detected: (),
}

impl HtmlGeolocationElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLGeolocationElement"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `StorageBucketManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucketManager`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StorageBucketManager {
    _detected: (),
}

impl StorageBucketManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "StorageBucketManager"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `StorageBucket`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageBucket`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StorageBucket {
    _detected: (),
}

impl StorageBucket {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "StorageBucket"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `StorageAccessHandle`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StorageAccessHandle {
    _detected: (),
}

impl StorageAccessHandle {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "StorageAccessHandle"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `StorageAccessHandle.SharedWorker`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.StorageAccessHandle.SharedWorker`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StorageAccessHandleSharedWorker {
    _detected: (),
}

impl StorageAccessHandleSharedWorker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "StorageAccessHandle.SharedWorker")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BeforeInstallPromptEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BeforeInstallPromptEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BeforeInstallPromptEvent {
    _detected: (),
}

impl BeforeInstallPromptEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "BeforeInstallPromptEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BeforeInstallPromptEvent.prompt`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BeforeInstallPromptEvent.prompt`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BeforeInstallPromptEventPrompt {
    _detected: (),
}

impl BeforeInstallPromptEventPrompt {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BeforeInstallPromptEvent.prompt")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BarcodeDetector`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.BarcodeDetector`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct BarcodeDetector {
    _detected: (),
}

impl BarcodeDetector {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "BarcodeDetector"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioDecoder`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioDecoder {
    _detected: (),
}

impl AudioDecoder {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "AudioDecoder"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `AudioDecoder.ondequeue`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.AudioDecoder.dequeue_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct AudioDecoderOndequeue {
    _detected: (),
}

impl AudioDecoderOndequeue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "AudioDecoder.ondequeue"))]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}
