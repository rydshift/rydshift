// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `XSLTProcessor`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.XSLTProcessor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct XsltProcessor {
    _detected: (),
}

impl XsltProcessor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XSLTProcessor"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VirtualKeyboard`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.VirtualKeyboard`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct VirtualKeyboard {
    _detected: (),
}

impl VirtualKeyboard {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "VirtualKeyboard"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WEBGL_compressed_texture_pvrtc`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WEBGL_compressed_texture_pvrtc`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WebglCompressedTexturePvrtc {
    _detected: (),
}

impl WebglCompressedTexturePvrtc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "WEBGL_compressed_texture_pvrtc")
    )]
    pub fn detect(scope: &crate::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ResizeObserverEntry.devicePixelContentBoxSize`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ResizeObserverEntry.devicePixelContentBoxSize`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ResizeObserverEntryDevicePixelContentBoxSize {
    _detected: (),
}

impl ResizeObserverEntryDevicePixelContentBoxSize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ResizeObserverEntry.devicePixelContentBoxSize")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentManager`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentManager {
    _detected: (),
}

impl PaymentManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PaymentManager"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentManager.enableDelegations`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentManager.enableDelegations`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentManagerEnableDelegations {
    _detected: (),
}

impl PaymentManagerEnableDelegations {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentManager.enableDelegations")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanMakePaymentEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CanMakePaymentEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct CanMakePaymentEvent {
    _detected: (),
}

impl CanMakePaymentEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CanMakePaymentEvent"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestEvent {
    _detected: (),
}

impl PaymentRequestEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PaymentRequestEvent"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestEvent.paymentOptions`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.paymentOptions`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestEventPaymentOptions {
    _detected: (),
}

impl PaymentRequestEventPaymentOptions {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequestEvent.paymentOptions")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestEvent.shippingOptions`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.shippingOptions`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestEventShippingOptions {
    _detected: (),
}

impl PaymentRequestEventShippingOptions {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequestEvent.shippingOptions")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestEvent.changePaymentMethod`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changePaymentMethod`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestEventChangePaymentMethod {
    _detected: (),
}

impl PaymentRequestEventChangePaymentMethod {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequestEvent.changePaymentMethod")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}
