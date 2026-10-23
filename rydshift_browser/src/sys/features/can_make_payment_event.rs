// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// Proof that the scope has `PaymentRequestEvent.changeShippingAddress`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changeShippingAddress`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestEventChangeShippingAddress {
    _detected: (),
}

impl PaymentRequestEventChangeShippingAddress {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequestEvent.changeShippingAddress")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestEvent.changeShippingOption`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changeShippingOption`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestEventChangeShippingOption {
    _detected: (),
}

impl PaymentRequestEventChangeShippingOption {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequestEvent.changeShippingOption")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFMessage`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFMessage`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NdefMessage {
    _detected: (),
}

impl NdefMessage {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NDEFMessage"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFRecord`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFRecord`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NdefRecord {
    _detected: (),
}

impl NdefRecord {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NDEFRecord"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFReader`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NdefReader {
    _detected: (),
}

impl NdefReader {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NDEFReader"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFReader.makeReadOnly`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReader.makeReadOnly`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NdefReaderMakeReadOnly {
    _detected: (),
}

impl NdefReaderMakeReadOnly {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NDEFReader.makeReadOnly"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NDEFReadingEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.NDEFReadingEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NdefReadingEvent {
    _detected: (),
}

impl NdefReadingEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NDEFReadingEvent"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
