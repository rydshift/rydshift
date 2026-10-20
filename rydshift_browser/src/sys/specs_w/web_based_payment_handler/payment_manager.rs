// What `web-based-payment-handler` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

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

/// `PaymentRequestEvent`: [MDN](https://developer.mozilla.org/docs/Web/API/PaymentRequestEvent).
/// Shipped by Blink, not by every engine (browser-compat-data `api.PaymentRequestEvent`).
#[cfg_attr(rydshift, rydshift::host(interface = "PaymentRequestEvent"))]
pub struct PaymentRequestEvent {
    pub(in crate::sys) parent: ExtendableEvent,
}

impl std::ops::Deref for PaymentRequestEvent {
    type Target = ExtendableEvent;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &ExtendableEvent {
        &self.parent
    }
}

impl Clone for PaymentRequestEvent {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for PaymentRequestEvent {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for PaymentRequestEvent {}

impl Handle for PaymentRequestEvent {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for PaymentRequestEvent {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "PaymentRequestEvent"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
