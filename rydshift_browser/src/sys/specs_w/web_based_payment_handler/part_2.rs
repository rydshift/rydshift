// What `web-based-payment-handler` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// The enumeration `PaymentDelegation`.
#[cfg_attr(rydshift, rydshift::host(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum PaymentDelegation {
    #[cfg_attr(rydshift, rydshift::host(value = "shippingAddress"))]
    ShippingAddress,
    #[cfg_attr(rydshift, rydshift::host(value = "payerName"))]
    PayerName,
    #[cfg_attr(rydshift, rydshift::host(value = "payerPhone"))]
    PayerPhone,
    #[cfg_attr(rydshift, rydshift::host(value = "payerEmail"))]
    PayerEmail,
}

/// The dictionary `PaymentRequestEventInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PaymentRequestEventInit {
    #[cfg_attr(rydshift, rydshift::host(member = "bubbles"))]
    pub bubbles: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "cancelable"))]
    pub cancelable: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "composed"))]
    pub composed: Option<bool>,
    #[cfg_attr(rydshift, rydshift::host(member = "topOrigin"))]
    pub top_origin: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "paymentRequestOrigin"))]
    pub payment_request_origin: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "paymentRequestId"))]
    pub payment_request_id: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "methodData"))]
    pub method_data: Option<Vec<PaymentMethodData>>,
    #[cfg_attr(rydshift, rydshift::host(member = "total"))]
    pub total: Option<PaymentCurrencyAmount>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifiers"))]
    pub modifiers: Option<Vec<PaymentDetailsModifier>>,
    #[cfg_attr(rydshift, rydshift::host(member = "paymentOptions"))]
    pub payment_options: Option<PaymentOptions>,
    #[cfg_attr(rydshift, rydshift::host(member = "shippingOptions"))]
    pub shipping_options: Option<Vec<PaymentShippingOption>>,
}

/// The dictionary `PaymentRequestDetailsUpdate`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct PaymentRequestDetailsUpdate {
    #[cfg_attr(rydshift, rydshift::host(member = "error"))]
    pub error: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "total"))]
    pub total: Option<PaymentCurrencyAmount>,
    #[cfg_attr(rydshift, rydshift::host(member = "modifiers"))]
    pub modifiers: Option<Vec<PaymentDetailsModifier>>,
    #[cfg_attr(rydshift, rydshift::host(member = "shippingOptions"))]
    pub shipping_options: Option<Vec<PaymentShippingOption>>,
    #[cfg_attr(rydshift, rydshift::host(member = "paymentMethodErrors"))]
    pub payment_method_errors: Option<JsValue>,
    #[cfg_attr(rydshift, rydshift::host(member = "shippingAddressErrors"))]
    pub shipping_address_errors: Option<AddressErrors>,
}

/// The dictionary `AddressInit`.
#[cfg_attr(rydshift, rydshift::host(dictionary))]
#[derive(Clone, Default)]
pub struct AddressInit {
    #[cfg_attr(rydshift, rydshift::host(member = "country"))]
    pub country: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "addressLine"))]
    pub address_line: Option<Vec<String>>,
    #[cfg_attr(rydshift, rydshift::host(member = "region"))]
    pub region: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "city"))]
    pub city: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "dependentLocality"))]
    pub dependent_locality: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "postalCode"))]
    pub postal_code: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "sortingCode"))]
    pub sorting_code: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "organization"))]
    pub organization: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "recipient"))]
    pub recipient: Option<String>,
    #[cfg_attr(rydshift, rydshift::host(member = "phone"))]
    pub phone: Option<String>,
}
