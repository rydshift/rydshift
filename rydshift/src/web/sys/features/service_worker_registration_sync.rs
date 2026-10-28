// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `ServiceWorkerRegistration.sync`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.sync`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerRegistrationSync {
    _detected: (),
}

impl ServiceWorkerRegistrationSync {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerRegistration.sync")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerRegistration.index`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.index`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerRegistrationIndex {
    _detected: (),
}

impl ServiceWorkerRegistrationIndex {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerRegistration.index")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerRegistration.cookies`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.cookies`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerRegistrationCookies {
    _detected: (),
}

impl ServiceWorkerRegistrationCookies {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerRegistration.cookies")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerRegistration.periodicSync`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.periodicSync`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerRegistrationPeriodicSync {
    _detected: (),
}

impl ServiceWorkerRegistrationPeriodicSync {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerRegistration.periodicSync")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerRegistration.paymentManager`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerRegistration.paymentManager`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerRegistrationPaymentManager {
    _detected: (),
}

impl ServiceWorkerRegistrationPaymentManager {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerRegistration.paymentManager")
    )]
    pub fn detect(scope: &crate::web::sys::Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.serviceWorker`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.serviceWorker`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeServiceWorker {
    _detected: (),
}

impl ServiceWorkerGlobalScopeServiceWorker {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.serviceWorker")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.onmessageerror`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.messageerror_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnmessageerror {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnmessageerror {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.onmessageerror")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.onbackgroundfetchsuccess`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.backgroundfetchsuccess_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnbackgroundfetchsuccess {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnbackgroundfetchsuccess {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.onbackgroundfetchsuccess")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.onbackgroundfetchfail`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.backgroundfetchfail_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnbackgroundfetchfail {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnbackgroundfetchfail {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.onbackgroundfetchfail")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ServiceWorkerGlobalScope.onbackgroundfetchabort`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.ServiceWorkerGlobalScope.backgroundfetchabort_event`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ServiceWorkerGlobalScopeOnbackgroundfetchabort {
    _detected: (),
}

impl ServiceWorkerGlobalScopeOnbackgroundfetchabort {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ServiceWorkerGlobalScope.onbackgroundfetchabort")
    )]
    pub fn detect(scope: &crate::web::sys::WorkerGlobalScope) -> Option<Self> {
        match scope.absent {}
    }
}
