// What `web-based-payment-handler` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl ServiceWorkerRegistration {
    /// `ServiceWorkerRegistration.paymentManager`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.paymentManager`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "paymentManager"))]
    pub fn payment_manager(
        &self,
        feature: crate::web::sys::features::ServiceWorkerRegistrationPaymentManager,
    ) -> PaymentManager {
        let _ = feature;
        match self.absent {}
    }
}

impl ServiceWorkerGlobalScope {
    /// `ServiceWorkerGlobalScope.oncanmakepayment`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.canmakepayment_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "oncanmakepayment"))]
    pub fn oncanmakepayment(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOncanmakepayment,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.oncanmakepayment`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.canmakepayment_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "oncanmakepayment"))]
    pub fn set_oncanmakepayment(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOncanmakepayment,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onpaymentrequest`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.paymentrequest_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpaymentrequest"))]
    pub fn onpaymentrequest(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOnpaymentrequest,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onpaymentrequest`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.paymentrequest_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpaymentrequest"))]
    pub fn set_onpaymentrequest(
        &self,
        feature: crate::web::sys::features::ServiceWorkerGlobalScopeOnpaymentrequest,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `PaymentManager`: [MDN](https://developer.mozilla.org/docs/Web/API/PaymentManager).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentManager`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "PaymentManager"))]
pub struct PaymentManager {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for PaymentManager {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PaymentManager {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PaymentManager {}

impl Handle for PaymentManager {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PaymentManager {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "PaymentManager"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PaymentManager {
    /// `PaymentManager.userHint`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentManager.userHint`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "userHint"))]
    pub fn user_hint(&self) -> String {
        match self.absent {}
    }

    /// `PaymentManager.userHint`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentManager.userHint`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "userHint"))]
    pub fn set_user_hint(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `PaymentManager.enableDelegations`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentManager.enableDelegations`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "enableDelegations", throws, promise)
    )]
    pub fn enable_delegations(
        &self,
        feature: crate::web::sys::features::PaymentManagerEnableDelegations,
        delegations: &[PaymentDelegation],
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, delegations);
        match self.absent {}
    }
}

/// `CanMakePaymentEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/CanMakePaymentEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CanMakePaymentEvent`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "CanMakePaymentEvent"))]
pub struct CanMakePaymentEvent {
    pub(in crate::web::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for CanMakePaymentEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for CanMakePaymentEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CanMakePaymentEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CanMakePaymentEvent {}

impl Handle for CanMakePaymentEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CanMakePaymentEvent {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "CanMakePaymentEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CanMakePaymentEvent {
    /// `new CanMakePaymentEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CanMakePaymentEvent.CanMakePaymentEvent`).
    #[cfg_attr(rydshift, rydshift_tool::web(constructor = "CanMakePaymentEvent"))]
    pub fn new(
        scope: &WorkerGlobalScope,
        feature: crate::web::sys::features::CanMakePaymentEvent,
        type_: &str,
    ) -> CanMakePaymentEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }
}
