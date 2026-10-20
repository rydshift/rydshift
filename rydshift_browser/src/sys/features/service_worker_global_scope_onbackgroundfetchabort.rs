// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `ServiceWorkerGlobalScope.onbackgroundfetchabort`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.backgroundfetchabort_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnbackgroundfetchabort {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnbackgroundfetchabort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ServiceWorkerGlobalScope.onbackgroundfetchabort")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.onbackgroundfetchclick`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.backgroundfetchclick_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnbackgroundfetchclick {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnbackgroundfetchclick {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ServiceWorkerGlobalScope.onbackgroundfetchclick")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.onpushsubscriptionchange`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.pushsubscriptionchange_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnpushsubscriptionchange {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnpushsubscriptionchange {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ServiceWorkerGlobalScope.onpushsubscriptionchange")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.oncanmakepayment`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.canmakepayment_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOncanmakepayment {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOncanmakepayment {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ServiceWorkerGlobalScope.oncanmakepayment")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.onpaymentrequest`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.paymentrequest_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnpaymentrequest {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnpaymentrequest {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ServiceWorkerGlobalScope.onpaymentrequest")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.onnotificationclick`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.notificationclick_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnnotificationclick {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnnotificationclick {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ServiceWorkerGlobalScope.onnotificationclick")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.onnotificationclose`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.notificationclose_event`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnnotificationclose {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnnotificationclose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "ServiceWorkerGlobalScope.onnotificationclose")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `WindowClient.ancestorOrigins`.
/// Shipped by WebKit, not by every engine (browser-compat-data `api.WindowClient.ancestorOrigins`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct WindowClientAncestorOrigins {
    _detected: (),
}

impl WindowClientAncestorOrigins {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "WindowClient.ancestorOrigins")
    )]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `InstallEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.InstallEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InstallEvent {
    _detected: (),
}

impl InstallEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "InstallEvent"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `InstallEvent.addRoutes`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.InstallEvent.addRoutes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct InstallEventAddRoutes {
    _detected: (),
}

impl InstallEventAddRoutes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "InstallEvent.addRoutes"))]
    pub fn detect(scope: &crate::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}
