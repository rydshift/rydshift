// What `web-based-payment-handler` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl PaymentRequestEvent {
    /// `new PaymentRequestEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.PaymentRequestEvent`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "PaymentRequestEvent"))]
    pub fn new(
        scope: &WorkerGlobalScope,
        feature: crate::features::PaymentRequestEvent,
        type_: &str,
    ) -> PaymentRequestEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }

    /// `new PaymentRequestEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.PaymentRequestEvent`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "PaymentRequestEvent"))]
    pub fn new_with_event_init_dict(
        scope: &WorkerGlobalScope,
        feature: crate::features::PaymentRequestEvent,
        type_: &str,
        event_init_dict: &PaymentRequestEventInit,
    ) -> PaymentRequestEvent {
        let _ = (feature, type_, event_init_dict);
        match scope.absent {}
    }

    /// `PaymentRequestEvent.topOrigin`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.topOrigin`).
    #[cfg_attr(rydshift, rydshift::host(getter = "topOrigin"))]
    pub fn top_origin(&self) -> String {
        match self.absent {}
    }

    /// `PaymentRequestEvent.paymentRequestOrigin`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.paymentRequestOrigin`).
    #[cfg_attr(rydshift, rydshift::host(getter = "paymentRequestOrigin"))]
    pub fn payment_request_origin(&self) -> String {
        match self.absent {}
    }

    /// `PaymentRequestEvent.paymentRequestId`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.paymentRequestId`).
    #[cfg_attr(rydshift, rydshift::host(getter = "paymentRequestId"))]
    pub fn payment_request_id(&self) -> String {
        match self.absent {}
    }

    /// `PaymentRequestEvent.methodData`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.methodData`).
    #[cfg_attr(rydshift, rydshift::host(getter = "methodData"))]
    pub fn method_data(&self) -> Vec<PaymentMethodData> {
        match self.absent {}
    }

    /// `PaymentRequestEvent.total`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.total`).
    #[cfg_attr(rydshift, rydshift::host(getter = "total"))]
    pub fn total(&self) -> JsValue {
        match self.absent {}
    }

    /// `PaymentRequestEvent.modifiers`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.modifiers`).
    #[cfg_attr(rydshift, rydshift::host(getter = "modifiers"))]
    pub fn modifiers(&self) -> Vec<PaymentDetailsModifier> {
        match self.absent {}
    }

    /// `PaymentRequestEvent.paymentOptions`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.paymentOptions`).
    #[cfg_attr(rydshift, rydshift::host(getter = "paymentOptions"))]
    pub fn payment_options(
        &self,
        feature: crate::features::PaymentRequestEventPaymentOptions,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentRequestEvent.shippingOptions`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.shippingOptions`).
    #[cfg_attr(rydshift, rydshift::host(getter = "shippingOptions"))]
    pub fn shipping_options(
        &self,
        feature: crate::features::PaymentRequestEventShippingOptions,
    ) -> Option<Vec<PaymentShippingOption>> {
        let _ = feature;
        match self.absent {}
    }
}

impl PaymentRequestEvent {
    /// `PaymentRequestEvent.openWindow`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.openWindow`).
    #[cfg_attr(rydshift, rydshift::host(method = "openWindow", throws, promise))]
    pub fn open_window(&self, url: &str) -> Promised<Result<Option<WindowClient>, JsError>> {
        let _ = url;
        match self.absent {}
    }

    /// `PaymentRequestEvent.changePaymentMethod`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changePaymentMethod`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "changePaymentMethod", throws, promise)
    )]
    pub fn change_payment_method(
        &self,
        feature: crate::features::PaymentRequestEventChangePaymentMethod,
        method_name: &str,
    ) -> Promised<Result<Option<PaymentRequestDetailsUpdate>, JsError>> {
        let _ = (feature, method_name);
        match self.absent {}
    }

    /// `PaymentRequestEvent.changePaymentMethod`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changePaymentMethod`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "changePaymentMethod", throws, promise)
    )]
    pub fn change_payment_method_with_method_details(
        &self,
        feature: crate::features::PaymentRequestEventChangePaymentMethod,
        method_name: &str,
        method_details: &JsValue,
    ) -> Promised<Result<Option<PaymentRequestDetailsUpdate>, JsError>> {
        let _ = (feature, method_name, method_details);
        match self.absent {}
    }

    /// `PaymentRequestEvent.changeShippingAddress`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changeShippingAddress`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "changeShippingAddress", throws, promise)
    )]
    pub fn change_shipping_address(
        &self,
        feature: crate::features::PaymentRequestEventChangeShippingAddress,
    ) -> Promised<Result<Option<PaymentRequestDetailsUpdate>, JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `PaymentRequestEvent.changeShippingAddress`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changeShippingAddress`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "changeShippingAddress", throws, promise)
    )]
    pub fn change_shipping_address_with_shipping_address(
        &self,
        feature: crate::features::PaymentRequestEventChangeShippingAddress,
        shipping_address: &AddressInit,
    ) -> Promised<Result<Option<PaymentRequestDetailsUpdate>, JsError>> {
        let _ = (feature, shipping_address);
        match self.absent {}
    }

    /// `PaymentRequestEvent.changeShippingOption`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent.changeShippingOption`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "changeShippingOption", throws, promise)
    )]
    pub fn change_shipping_option(
        &self,
        feature: crate::features::PaymentRequestEventChangeShippingOption,
        shipping_option: &str,
    ) -> Promised<Result<Option<PaymentRequestDetailsUpdate>, JsError>> {
        let _ = (feature, shipping_option);
        match self.absent {}
    }
}

impl ServiceWorkerRegistration {
    /// `ServiceWorkerRegistration.paymentManager`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.paymentManager`).
    #[cfg_attr(rydshift, rydshift::host(getter = "paymentManager"))]
    pub fn payment_manager(
        &self,
        feature: crate::features::ServiceWorkerRegistrationPaymentManager,
    ) -> PaymentManager {
        let _ = feature;
        match self.absent {}
    }
}
