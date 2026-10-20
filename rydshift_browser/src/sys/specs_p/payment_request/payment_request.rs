// What `payment-request` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `PaymentRequest`: [MDN](https://developer.mozilla.org/docs/Web/API/PaymentRequest).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest`).
#[cfg_attr(rydshift, rydshift::host(interface = "PaymentRequest"))]
pub struct PaymentRequest {
    pub(in crate::sys) parent: EventTarget,
}

impl std::ops::Deref for PaymentRequest {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for PaymentRequest {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PaymentRequest {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PaymentRequest {}

impl Handle for PaymentRequest {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PaymentRequest {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PaymentRequest"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PaymentRequest {
    /// `new PaymentRequest(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.PaymentRequest`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "PaymentRequest"))]
    pub fn new(
        scope: &Window,
        feature: crate::features::PaymentRequest,
        method_data: &[PaymentMethodData],
        details: &PaymentDetailsInit,
    ) -> PaymentRequest {
        let _ = (feature, method_data, details);
        match scope.absent {}
    }

    /// `new PaymentRequest(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.PaymentRequest`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "PaymentRequest"))]
    pub fn new_with_options(
        scope: &Window,
        feature: crate::features::PaymentRequest,
        method_data: &[PaymentMethodData],
        details: &PaymentDetailsInit,
        options: &PaymentOptions,
    ) -> PaymentRequest {
        let _ = (feature, method_data, details, options);
        match scope.absent {}
    }

    /// `PaymentRequest.show`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.show`).
    #[cfg_attr(rydshift, rydshift::host(method = "show", throws, promise))]
    pub fn show(&self) -> Promised<Result<PaymentResponse, JsError>> {
        match self.absent {}
    }

    /// `PaymentRequest.abort`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.abort`).
    #[cfg_attr(rydshift, rydshift::host(method = "abort", throws, promise))]
    pub fn abort(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }

    /// `PaymentRequest.canMakePayment`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.canMakePayment`).
    #[cfg_attr(rydshift, rydshift::host(method = "canMakePayment", throws, promise))]
    pub fn can_make_payment(
        &self,
        feature: crate::features::PaymentRequestCanMakePayment,
    ) -> Promised<Result<bool, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentRequest.id`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.id`).
    #[cfg_attr(rydshift, rydshift::host(getter = "id"))]
    pub fn id(&self, feature: crate::features::PaymentRequestId) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentRequest.shippingAddress`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.shippingAddress`).
    #[cfg_attr(rydshift, rydshift::host(getter = "shippingAddress"))]
    pub fn shipping_address(&self) -> JsValue {
        match self.absent {}
    }

    /// `PaymentRequest.shippingOption`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.shippingOption`).
    #[cfg_attr(rydshift, rydshift::host(getter = "shippingOption"))]
    pub fn shipping_option(&self) -> Option<String> {
        match self.absent {}
    }

    /// `PaymentRequest.shippingType`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.shippingType`).
    #[cfg_attr(rydshift, rydshift::host(getter = "shippingType"))]
    pub fn shipping_type(
        &self,
        feature: crate::features::PaymentRequestShippingType,
    ) -> Option<PaymentShippingType> {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentRequest.onshippingaddresschange`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.shippingaddresschange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onshippingaddresschange"))]
    pub fn onshippingaddresschange(&self) -> JsValue {
        match self.absent {}
    }
}
