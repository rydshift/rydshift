// What `payment-request` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PaymentResponse {
    /// `PaymentResponse.complete`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.complete`).
    #[cfg_attr(rydshift, rydshift::host(method = "complete", throws, promise))]
    pub fn complete_with_result(&self, result: PaymentComplete) -> Promised<Result<(), JsError>> {
        let _ = result;
        match self.absent {}
    }

    /// `PaymentResponse.complete`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.complete`).
    #[cfg_attr(rydshift, rydshift::host(method = "complete", throws, promise))]
    pub fn complete_with_result_and_details(
        &self,
        result: PaymentComplete,
        details: &PaymentCompleteDetails,
    ) -> Promised<Result<(), JsError>> {
        let _ = (result, details);
        match self.absent {}
    }

    /// `PaymentResponse.retry`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.retry`).
    #[cfg_attr(rydshift, rydshift::host(method = "retry", throws, promise))]
    pub fn retry(
        &self,
        feature: crate::features::PaymentResponseRetry,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentResponse.retry`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.retry`).
    #[cfg_attr(rydshift, rydshift::host(method = "retry", throws, promise))]
    pub fn retry_with_error_fields(
        &self,
        feature: crate::features::PaymentResponseRetry,
        error_fields: &PaymentValidationErrors,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, error_fields);
        match self.absent {}
    }

    /// `PaymentResponse.onpayerdetailchange`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.payerdetailchange_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onpayerdetailchange"))]
    pub fn onpayerdetailchange(
        &self,
        feature: crate::features::PaymentResponseOnpayerdetailchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentResponse.onpayerdetailchange`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.payerdetailchange_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onpayerdetailchange"))]
    pub fn set_onpayerdetailchange(
        &self,
        feature: crate::features::PaymentResponseOnpayerdetailchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `PaymentMethodChangeEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PaymentMethodChangeEvent).
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentMethodChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(interface = "PaymentMethodChangeEvent"))]
pub struct PaymentMethodChangeEvent {
    pub(in crate::sys) parent: PaymentRequestUpdateEvent,
}

impl std::ops::Deref for PaymentMethodChangeEvent {
    type Target = PaymentRequestUpdateEvent;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &PaymentRequestUpdateEvent {
        &self.parent
    }
}

impl Clone for PaymentMethodChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PaymentMethodChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PaymentMethodChangeEvent {}

impl Handle for PaymentMethodChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PaymentMethodChangeEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PaymentMethodChangeEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PaymentMethodChangeEvent {
    /// `new PaymentMethodChangeEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentMethodChangeEvent.PaymentMethodChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "PaymentMethodChangeEvent", throws)
    )]
    pub fn new(
        scope: &Window,
        feature: crate::features::PaymentMethodChangeEvent,
        type_: &str,
    ) -> Result<PaymentMethodChangeEvent, JsError> {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new PaymentMethodChangeEvent(..)`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentMethodChangeEvent.PaymentMethodChangeEvent`).
    #[cfg_attr(
        rydshift,
        rydshift::host(constructor = "PaymentMethodChangeEvent", throws)
    )]
    pub fn new_with_event_init_dict(
        scope: &Window,
        feature: crate::features::PaymentMethodChangeEvent,
        type_: &str,
        event_init_dict: &PaymentMethodChangeEventInit,
    ) -> Result<PaymentMethodChangeEvent, JsError> {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `PaymentMethodChangeEvent.methodName`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentMethodChangeEvent.methodName`).
    #[cfg_attr(rydshift, rydshift::host(getter = "methodName"))]
    pub fn method_name(&self) -> String {
        match self.absent {}
    }

    /// `PaymentMethodChangeEvent.methodDetails`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentMethodChangeEvent.methodDetails`).
    #[cfg_attr(rydshift, rydshift::host(getter = "methodDetails"))]
    pub fn method_details(&self) -> JsValue {
        match self.absent {}
    }
}
