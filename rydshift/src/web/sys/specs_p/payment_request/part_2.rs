// What `payment-request` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PaymentResponse {
    /// `PaymentResponse.toJSON`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.toJSON`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "toJSON"))]
    pub fn to_json(&self, feature: crate::web::sys::features::PaymentResponseToJson) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentResponse.requestId`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.requestId`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "requestId"))]
    pub fn request_id(
        &self,
        feature: crate::web::sys::features::PaymentResponseRequestId,
    ) -> String {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentResponse.methodName`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.methodName`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "methodName"))]
    pub fn method_name(&self) -> String {
        match self.absent {}
    }

    /// `PaymentResponse.details`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.details`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "details"))]
    pub fn details(&self) -> JsValue {
        match self.absent {}
    }

    /// `PaymentResponse.shippingAddress`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.shippingAddress`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shippingAddress"))]
    pub fn shipping_address(&self) -> JsValue {
        match self.absent {}
    }

    /// `PaymentResponse.shippingOption`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.shippingOption`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "shippingOption"))]
    pub fn shipping_option(&self) -> Option<String> {
        match self.absent {}
    }

    /// `PaymentResponse.payerName`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.payerName`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "payerName"))]
    pub fn payer_name(
        &self,
        feature: crate::web::sys::features::PaymentResponsePayerName,
    ) -> Option<String> {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentResponse.payerEmail`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.payerEmail`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "payerEmail"))]
    pub fn payer_email(&self) -> Option<String> {
        match self.absent {}
    }

    /// `PaymentResponse.payerPhone`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.payerPhone`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "payerPhone"))]
    pub fn payer_phone(&self) -> Option<String> {
        match self.absent {}
    }

    /// `PaymentResponse.complete`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.complete`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "complete", throws, promise))]
    pub fn complete(&self) -> Promised<Result<(), JsError>> {
        match self.absent {}
    }
}

impl PaymentResponse {
    /// `PaymentResponse.complete`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.complete`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "complete", throws, promise))]
    pub fn complete_with_result(&self, result: PaymentComplete) -> Promised<Result<(), JsError>> {
        let _ = result;
        match self.absent {}
    }

    /// `PaymentResponse.complete`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.complete`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "complete", throws, promise))]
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
    #[cfg_attr(rydshift, rydshift_tool::web(method = "retry", throws, promise))]
    pub fn retry(
        &self,
        feature: crate::web::sys::features::PaymentResponseRetry,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentResponse.retry`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.retry`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "retry", throws, promise))]
    pub fn retry_with_error_fields(
        &self,
        feature: crate::web::sys::features::PaymentResponseRetry,
        error_fields: &PaymentValidationErrors,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, error_fields);
        match self.absent {}
    }

    /// `PaymentResponse.onpayerdetailchange`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.payerdetailchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpayerdetailchange"))]
    pub fn onpayerdetailchange(
        &self,
        feature: crate::web::sys::features::PaymentResponseOnpayerdetailchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentResponse.onpayerdetailchange`, written.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PaymentResponse.payerdetailchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpayerdetailchange"))]
    pub fn set_onpayerdetailchange(
        &self,
        feature: crate::web::sys::features::PaymentResponseOnpayerdetailchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}
