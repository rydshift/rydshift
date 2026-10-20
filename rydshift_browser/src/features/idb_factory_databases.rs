//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, Window};

/// Proof that the scope has `IDBFactory.databases`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.IDBFactory.databases`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct IdbFactoryDatabases {
    _detected: (),
}

impl IdbFactoryDatabases {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "IDBFactory.databases"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IDBObjectStore.getAllRecords`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IDBObjectStore.getAllRecords`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct IdbObjectStoreGetAllRecords {
    _detected: (),
}

impl IdbObjectStoreGetAllRecords {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "IDBObjectStore.getAllRecords")
    )]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IDBIndex.getAllRecords`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IDBIndex.getAllRecords`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct IdbIndexGetAllRecords {
    _detected: (),
}

impl IdbIndexGetAllRecords {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "IDBIndex.getAllRecords"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IDBRecord`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.IDBRecord`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct IdbRecord {
    _detected: (),
}

impl IdbRecord {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "IDBRecord"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `IDBTransaction.durability`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.IDBTransaction.durability`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct IdbTransactionDurability {
    _detected: (),
}

impl IdbTransactionDurability {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "IDBTransaction.durability"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Gyroscope`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Gyroscope`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Gyroscope {
    _detected: (),
}

impl Gyroscope {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Gyroscope"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Scheduling`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Scheduling`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Scheduling {
    _detected: (),
}

impl Scheduling {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Scheduling"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FragmentDirective`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.FragmentDirective`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FragmentDirective {
    _detected: (),
}

impl FragmentDirective {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "FragmentDirective"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Presentation`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Presentation`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Presentation {
    _detected: (),
}

impl Presentation {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Presentation"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationReceiver`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationReceiver`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PresentationReceiver {
    _detected: (),
}

impl PresentationReceiver {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PresentationReceiver"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationRequest`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationRequest`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PresentationRequest {
    _detected: (),
}

impl PresentationRequest {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PresentationRequest"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationAvailability`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationAvailability`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PresentationAvailability {
    _detected: (),
}

impl PresentationAvailability {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PresentationAvailability"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnectionAvailableEvent`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnectionAvailableEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PresentationConnectionAvailableEvent {
    _detected: (),
}

impl PresentationConnectionAvailableEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "PresentationConnectionAvailableEvent")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PresentationConnection {
    _detected: (),
}

impl PresentationConnection {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PresentationConnection"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection.url`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.url`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PresentationConnectionUrl {
    _detected: (),
}

impl PresentationConnectionUrl {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "PresentationConnection.url"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection.close`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.close`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PresentationConnectionClose {
    _detected: (),
}

impl PresentationConnectionClose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PresentationConnection.close")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PresentationConnection.terminate`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.PresentationConnection.terminate`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PresentationConnectionTerminate {
    _detected: (),
}

impl PresentationConnectionTerminate {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PresentationConnection.terminate")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
