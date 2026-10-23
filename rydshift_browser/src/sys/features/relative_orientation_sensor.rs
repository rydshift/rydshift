// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `RelativeOrientationSensor`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RelativeOrientationSensor`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct RelativeOrientationSensor {
    _detected: (),
}

impl RelativeOrientationSensor {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "RelativeOrientationSensor"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformancePaintTiming.paintTime`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PerformancePaintTiming.paintTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformancePaintTimingPaintTime {
    _detected: (),
}

impl PerformancePaintTimingPaintTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformancePaintTiming.paintTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformancePaintTiming.presentationTime`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.PerformancePaintTiming.presentationTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformancePaintTimingPresentationTime {
    _detected: (),
}

impl PerformancePaintTimingPresentationTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformancePaintTiming.presentationTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequest`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequest {
    _detected: (),
}

impl PaymentRequest {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PaymentRequest"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequest.canMakePayment`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.canMakePayment`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestCanMakePayment {
    _detected: (),
}

impl PaymentRequestCanMakePayment {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequest.canMakePayment")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequest.id`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.id`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestId {
    _detected: (),
}

impl PaymentRequestId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PaymentRequest.id"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequest.shippingType`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.shippingType`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestShippingType {
    _detected: (),
}

impl PaymentRequestShippingType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequest.shippingType")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequest.onpaymentmethodchange`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.paymentmethodchange_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestOnpaymentmethodchange {
    _detected: (),
}

impl PaymentRequestOnpaymentmethodchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequest.onpaymentmethodchange")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequest.securePaymentConfirmationAvailability`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequest.securePaymentConfirmationAvailability_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestSecurePaymentConfirmationAvailability {
    _detected: (),
}

impl PaymentRequestSecurePaymentConfirmationAvailability {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PaymentRequest.securePaymentConfirmationAvailability")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequest.getSecurePaymentConfirmationCapabilities`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequest.getSecurePaymentConfirmationCapabilities_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentRequestGetSecurePaymentConfirmationCapabilities {
    _detected: (),
}

impl PaymentRequestGetSecurePaymentConfirmationCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PaymentRequest.getSecurePaymentConfirmationCapabilities")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentResponse`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PaymentResponse {
    _detected: (),
}

impl PaymentResponse {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PaymentResponse"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
