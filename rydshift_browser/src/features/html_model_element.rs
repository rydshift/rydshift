//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, Window};

/// Proof that the scope has `HTMLModelElement`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.HTMLModelElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlModelElement {
    _detected: (),
}

impl HtmlModelElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLModelElement"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequest`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentRequest {
    _detected: (),
}

impl PaymentRequest {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PaymentRequest"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequest.canMakePayment`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.canMakePayment`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentRequestCanMakePayment {
    _detected: (),
}

impl PaymentRequestCanMakePayment {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequest.canMakePayment")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequest.id`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.id`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentRequestId {
    _detected: (),
}

impl PaymentRequestId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PaymentRequest.id"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequest.shippingType`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.shippingType`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentRequestShippingType {
    _detected: (),
}

impl PaymentRequestShippingType {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PaymentRequest.shippingType")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequest.securePaymentConfirmationAvailability`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequest.securePaymentConfirmationAvailability_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentRequestSecurePaymentConfirmationAvailability {
    _detected: (),
}

impl PaymentRequestSecurePaymentConfirmationAvailability {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PaymentRequest.securePaymentConfirmationAvailability")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequest.getSecurePaymentConfirmationCapabilities`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequest.getSecurePaymentConfirmationCapabilities_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentRequestGetSecurePaymentConfirmationCapabilities {
    _detected: (),
}

impl PaymentRequestGetSecurePaymentConfirmationCapabilities {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_static = "PaymentRequest.getSecurePaymentConfirmationCapabilities")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentResponse`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentResponse {
    _detected: (),
}

impl PaymentResponse {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PaymentResponse"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentResponse.toJSON`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.toJSON`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentResponseToJson {
    _detected: (),
}

impl PaymentResponseToJson {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PaymentResponse.toJSON"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentResponse.requestId`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.requestId`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentResponseRequestId {
    _detected: (),
}

impl PaymentResponseRequestId {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PaymentResponse.requestId"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentResponse.payerName`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.payerName`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentResponsePayerName {
    _detected: (),
}

impl PaymentResponsePayerName {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PaymentResponse.payerName"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentResponse.retry`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.retry`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentResponseRetry {
    _detected: (),
}

impl PaymentResponseRetry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PaymentResponse.retry"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentMethodChangeEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentMethodChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentMethodChangeEvent {
    _detected: (),
}

impl PaymentMethodChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PaymentMethodChangeEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PaymentRequestUpdateEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequestUpdateEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PaymentRequestUpdateEvent {
    _detected: (),
}

impl PaymentRequestUpdateEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PaymentRequestUpdateEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PictureInPictureWindow`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureWindow`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PictureInPictureWindow {
    _detected: (),
}

impl PictureInPictureWindow {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PictureInPictureWindow"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PictureInPictureEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PictureInPictureEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PictureInPictureEvent {
    _detected: (),
}

impl PictureInPictureEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PictureInPictureEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `RestrictionTarget`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.RestrictionTarget`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RestrictionTarget {
    _detected: (),
}

impl RestrictionTarget {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "RestrictionTarget"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}
