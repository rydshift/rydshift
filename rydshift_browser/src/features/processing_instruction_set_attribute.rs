//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, ProcessingInstruction, ResizeObserverEntry, Window, WorkerGlobalScope};

/// Proof that the scope has `ProcessingInstruction.setAttribute`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.setAttribute`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ProcessingInstructionSetAttribute {
    _detected: (),
}

impl ProcessingInstructionSetAttribute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ProcessingInstruction.setAttribute")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ProcessingInstruction.removeAttribute`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.removeAttribute`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ProcessingInstructionRemoveAttribute {
    _detected: (),
}

impl ProcessingInstructionRemoveAttribute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ProcessingInstruction.removeAttribute")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ProcessingInstruction.toggleAttribute`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.toggleAttribute`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ProcessingInstructionToggleAttribute {
    _detected: (),
}

impl ProcessingInstructionToggleAttribute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ProcessingInstruction.toggleAttribute")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ProcessingInstruction.hasAttribute`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ProcessingInstruction.hasAttribute`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ProcessingInstructionHasAttribute {
    _detected: (),
}

impl ProcessingInstructionHasAttribute {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ProcessingInstruction.hasAttribute")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XSLTProcessor`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.XSLTProcessor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XsltProcessor {
    _detected: (),
}

impl XsltProcessor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XSLTProcessor"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `VirtualKeyboard`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.VirtualKeyboard`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct VirtualKeyboard {
    _detected: (),
}

impl VirtualKeyboard {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "VirtualKeyboard"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WEBGL_compressed_texture_pvrtc`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.WEBGL_compressed_texture_pvrtc`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct WebglCompressedTexturePvrtc {
    _detected: (),
}

impl WebglCompressedTexturePvrtc {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "WEBGL_compressed_texture_pvrtc")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ResizeObserverEntry.devicePixelContentBoxSize`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ResizeObserverEntry.devicePixelContentBoxSize`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ResizeObserverEntryDevicePixelContentBoxSize {
    _detected: (),
}

impl ResizeObserverEntryDevicePixelContentBoxSize {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ResizeObserverEntry.devicePixelContentBoxSize")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentManager`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentManager {
    _detected: (),
}

impl PaymentManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PaymentManager"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentManager.enableDelegations`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentManager.enableDelegations`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentManagerEnableDelegations {
    _detected: (),
}

impl PaymentManagerEnableDelegations {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentManager.enableDelegations")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `CanMakePaymentEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.CanMakePaymentEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct CanMakePaymentEvent {
    _detected: (),
}

impl CanMakePaymentEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "CanMakePaymentEvent"))]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentRequestEvent {
    _detected: (),
}

impl PaymentRequestEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PaymentRequestEvent"))]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestEvent.paymentOptions`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.paymentOptions`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentRequestEventPaymentOptions {
    _detected: (),
}

impl PaymentRequestEventPaymentOptions {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequestEvent.paymentOptions")
    )]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestEvent.shippingOptions`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.shippingOptions`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentRequestEventShippingOptions {
    _detected: (),
}

impl PaymentRequestEventShippingOptions {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequestEvent.shippingOptions")
    )]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestEvent.changePaymentMethod`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changePaymentMethod`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentRequestEventChangePaymentMethod {
    _detected: (),
}

impl PaymentRequestEventChangePaymentMethod {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequestEvent.changePaymentMethod")
    )]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestEvent.changeShippingAddress`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changeShippingAddress`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentRequestEventChangeShippingAddress {
    _detected: (),
}

impl PaymentRequestEventChangeShippingAddress {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequestEvent.changeShippingAddress")
    )]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestEvent.changeShippingOption`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changeShippingOption`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentRequestEventChangeShippingOption {
    _detected: (),
}

impl PaymentRequestEventChangeShippingOption {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequestEvent.changeShippingOption")
    )]
    pub fn detect(scope: &WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}
