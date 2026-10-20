// What `payment-request` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PaymentRequest {
    /// `PaymentRequest.onshippingaddresschange`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.shippingaddresschange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onshippingaddresschange"))]
    pub fn set_onshippingaddresschange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `PaymentRequest.onshippingoptionchange`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.shippingoptionchange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onshippingoptionchange"))]
    pub fn onshippingoptionchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `PaymentRequest.onshippingoptionchange`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.shippingoptionchange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onshippingoptionchange"))]
    pub fn set_onshippingoptionchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `PaymentRequest.onpaymentmethodchange`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.paymentmethodchange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onpaymentmethodchange"))]
    pub fn onpaymentmethodchange(
        &self,
        feature: crate::features::PaymentRequestOnpaymentmethodchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentRequest.onpaymentmethodchange`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.paymentmethodchange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onpaymentmethodchange"))]
    pub fn set_onpaymentmethodchange(
        &self,
        feature: crate::features::PaymentRequestOnpaymentmethodchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `PaymentResponse`: [MDN](https://developer.mozilla.org/docs/Web/API/PaymentResponse).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse`).
#[cfg_attr(rydshift, rydshift::host(interface = "PaymentResponse"))]
pub struct PaymentResponse {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for PaymentResponse {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for PaymentResponse {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PaymentResponse {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PaymentResponse {}

impl Handle for PaymentResponse {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PaymentResponse {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PaymentResponse"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PaymentResponse {
    /// `PaymentResponse.toJSON`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.toJSON`).
    #[cfg_attr(rydshift, rydshift::host(method = "toJSON"))]
    pub fn to_json(&self, feature: crate::features::PaymentResponseToJson) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentResponse.requestId`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.requestId`).
    #[cfg_attr(rydshift, rydshift::host(getter = "requestId"))]
    pub fn request_id(&self, feature: crate::features::PaymentResponseRequestId) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentResponse.methodName`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.methodName`).
    #[cfg_attr(rydshift, rydshift::host(getter = "methodName"))]
    pub fn method_name(&self) -> String {
        match self.absent {}
    }

    /// `PaymentResponse.details`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.details`).
    #[cfg_attr(rydshift, rydshift::host(getter = "details"))]
    pub fn details(&self) -> JsValue {
        match self.absent {}
    }

    /// `PaymentResponse.shippingAddress`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.shippingAddress`).
    #[cfg_attr(rydshift, rydshift::host(getter = "shippingAddress"))]
    pub fn shipping_address(&self) -> JsValue {
        match self.absent {}
    }

    /// `PaymentResponse.shippingOption`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.shippingOption`).
    #[cfg_attr(rydshift, rydshift::host(getter = "shippingOption"))]
    pub fn shipping_option(&self) -> Option<String> {
        match self.absent {}
    }

    /// `PaymentResponse.payerName`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.payerName`).
    #[cfg_attr(rydshift, rydshift::host(getter = "payerName"))]
    pub fn payer_name(&self, feature: crate::features::PaymentResponsePayerName) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentResponse.payerEmail`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.payerEmail`).
    #[cfg_attr(rydshift, rydshift::host(getter = "payerEmail"))]
    pub fn payer_email(&self) -> Option<String> {
        match self.absent {}
    }

    /// `PaymentResponse.payerPhone`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.payerPhone`).
    #[cfg_attr(rydshift, rydshift::host(getter = "payerPhone"))]
    pub fn payer_phone(&self) -> Option<String> {
        match self.absent {}
    }

    /// `PaymentResponse.complete`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.complete`).
    #[cfg_attr(rydshift, rydshift::host(method = "complete", throws, promise))]
    pub fn complete(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }
}
