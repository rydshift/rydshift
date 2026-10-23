// What `web-based-payment-handler` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

impl ServiceWorkerGlobalScope {
    /// `ServiceWorkerGlobalScope.oncanmakepayment`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.canmakepayment_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "oncanmakepayment"))]
    pub fn oncanmakepayment(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOncanmakepayment,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.oncanmakepayment`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.canmakepayment_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "oncanmakepayment"))]
    pub fn set_oncanmakepayment(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOncanmakepayment,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onpaymentrequest`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.paymentrequest_event`).
    #[cfg_attr(rydshift, rydshift::host(getter = "onpaymentrequest"))]
    pub fn onpaymentrequest(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOnpaymentrequest,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `ServiceWorkerGlobalScope.onpaymentrequest`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.paymentrequest_event`).
    #[cfg_attr(rydshift, rydshift::host(setter = "onpaymentrequest"))]
    pub fn set_onpaymentrequest(
        &self,
        feature: crate::features::ServiceWorkerGlobalScopeOnpaymentrequest,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }
}

/// `PaymentManager`: [MDN](https://developer.mozilla.org/docs/Web/API/PaymentManager).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentManager`).
#[cfg_attr(rydshift, rydshift::host(interface = "PaymentManager"))]
pub struct PaymentManager {
    pub(in crate::sys) absent: Absent,
}

impl Clone for PaymentManager {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PaymentManager {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PaymentManager {}

impl Handle for PaymentManager {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PaymentManager {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PaymentManager"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl PaymentManager {
    /// `PaymentManager.userHint`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentManager.userHint`).
    #[cfg_attr(rydshift, rydshift::host(getter = "userHint"))]
    pub fn user_hint(&self) -> String {
        match self.absent {}
    }

    /// `PaymentManager.userHint`, written.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentManager.userHint`).
    #[cfg_attr(rydshift, rydshift::host(setter = "userHint"))]
    pub fn set_user_hint(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `PaymentManager.enableDelegations`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentManager.enableDelegations`).
    #[cfg_attr(
        rydshift,
        rydshift::host(method = "enableDelegations", throws, promise)
    )]
    pub fn enable_delegations(
        &self,
        feature: crate::features::PaymentManagerEnableDelegations,
        delegations: &[PaymentDelegation],
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, delegations);
        match self.absent {}
    }
}

/// `CanMakePaymentEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/CanMakePaymentEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.CanMakePaymentEvent`).
#[cfg_attr(rydshift, rydshift::host(interface = "CanMakePaymentEvent"))]
pub struct CanMakePaymentEvent {
    pub(in crate::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for CanMakePaymentEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for CanMakePaymentEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for CanMakePaymentEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for CanMakePaymentEvent {}

impl Handle for CanMakePaymentEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for CanMakePaymentEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "CanMakePaymentEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl CanMakePaymentEvent {
    /// `new CanMakePaymentEvent(..)`.
    /// Shipped by Blink, not by every engine (browser-compat-data `api.CanMakePaymentEvent.CanMakePaymentEvent`).
    #[cfg_attr(rydshift, rydshift::host(constructor = "CanMakePaymentEvent"))]
    pub fn new(
        scope: &WorkerGlobalScope,
        feature: crate::features::CanMakePaymentEvent,
        type_: &str,
    ) -> CanMakePaymentEvent {
        let _ = (feature, type_);
        match scope.absent {}
    }
}
