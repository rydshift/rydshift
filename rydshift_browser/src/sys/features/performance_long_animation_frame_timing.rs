// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `PerformanceLongAnimationFrameTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceLongAnimationFrameTiming {
    _detected: (),
}

impl PerformanceLongAnimationFrameTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "PerformanceLongAnimationFrameTiming")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceLongAnimationFrameTiming.paintTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming.paintTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceLongAnimationFrameTimingPaintTime {
    _detected: (),
}

impl PerformanceLongAnimationFrameTimingPaintTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceLongAnimationFrameTiming.paintTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceLongAnimationFrameTiming.presentationTime`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceLongAnimationFrameTiming.presentationTime`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceLongAnimationFrameTimingPresentationTime {
    _detected: (),
}

impl PerformanceLongAnimationFrameTimingPresentationTime {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PerformanceLongAnimationFrameTiming.presentationTime")
    )]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PerformanceScriptTiming`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PerformanceScriptTiming`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct PerformanceScriptTiming {
    _detected: (),
}

impl PerformanceScriptTiming {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PerformanceScriptTiming"))]
    pub fn detect(scope: &crate::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLModelElement`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLModelElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct HtmlModelElement {
    _detected: (),
}

impl HtmlModelElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLModelElement"))]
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
