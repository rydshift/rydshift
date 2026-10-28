// What `payment-request` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PaymentRequest {
    /// `PaymentRequest.onshippingaddresschange`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.shippingaddresschange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onshippingaddresschange"))]
    pub fn set_onshippingaddresschange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `PaymentRequest.onshippingoptionchange`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.shippingoptionchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onshippingoptionchange"))]
    pub fn onshippingoptionchange(&self) -> JsValue {
        match self.absent {}
    }

    /// `PaymentRequest.onshippingoptionchange`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.shippingoptionchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onshippingoptionchange"))]
    pub fn set_onshippingoptionchange(&self, value: Option<&JsFunction>) {
        let _ = value;
        match self.absent {}
    }

    /// `PaymentRequest.onpaymentmethodchange`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.paymentmethodchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpaymentmethodchange"))]
    pub fn onpaymentmethodchange(
        &self,
        feature: crate::web::sys::features::PaymentRequestOnpaymentmethodchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentRequest.onpaymentmethodchange`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentRequest.paymentmethodchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpaymentmethodchange"))]
    pub fn set_onpaymentmethodchange(
        &self,
        feature: crate::web::sys::features::PaymentRequestOnpaymentmethodchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `PaymentResponse`: [MDN](https://developer.mozilla.org/docs/Web/API/PaymentResponse).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PaymentResponse"))]
pub struct PaymentResponse {
    pub(in crate::web::sys) parent: EventTarget,
}

impl std::ops::Deref for PaymentResponse {
    type Target = EventTarget;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &EventTarget {
        &self.parent
    }
}

impl Clone for PaymentResponse {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PaymentResponse {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PaymentResponse {}

impl Handle for PaymentResponse {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PaymentResponse {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PaymentResponse"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
