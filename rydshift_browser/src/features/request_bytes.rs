//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{Global, Request, Response, Window};

/// Proof that the scope has `Request.bytes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Request.bytes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RequestBytes {
    _detected: (),
}

impl RequestBytes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.bytes"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.formData`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Request.formData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RequestFormData {
    _detected: (),
}

impl RequestFormData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.formData"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Request.textStream`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Request.textStream`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct RequestTextStream {
    _detected: (),
}

impl RequestTextStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Request.textStream"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Response.bytes`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Response.bytes`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ResponseBytes {
    _detected: (),
}

impl ResponseBytes {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Response.bytes"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Response.formData`.
/// Shipped by Gecko, WebKit, not by every engine (browser-compat-data `api.Response.formData`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ResponseFormData {
    _detected: (),
}

impl ResponseFormData {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Response.formData"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Response.textStream`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Response.textStream`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct ResponseTextStream {
    _detected: (),
}

impl ResponseTextStream {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Response.textStream"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `FetchLaterResult`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.FetchLaterResult`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct FetchLaterResult {
    _detected: (),
}

impl FetchLaterResult {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "FetchLaterResult"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Scheduler`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Scheduler`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct Scheduler {
    _detected: (),
}

impl Scheduler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "Scheduler"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Scheduler.yield`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.Scheduler.yield`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct SchedulerYield {
    _detected: (),
}

impl SchedulerYield {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "Scheduler.yield"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TaskPriorityChangeEvent`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskPriorityChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TaskPriorityChangeEvent {
    _detected: (),
}

impl TaskPriorityChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TaskPriorityChangeEvent"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TaskController`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskController`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TaskController {
    _detected: (),
}

impl TaskController {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TaskController"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TaskSignal`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TaskSignal {
    _detected: (),
}

impl TaskSignal {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "TaskSignal"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `TaskSignal.any`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.TaskSignal.any_static`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct TaskSignalAny {
    _detected: (),
}

impl TaskSignalAny {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_static = "TaskSignal.any"))]
    pub fn detect(scope: &Global) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRHand`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRHand`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrHand {
    _detected: (),
}

impl XrHand {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRHand"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRJointSpace`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRJointSpace`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrJointSpace {
    _detected: (),
}

impl XrJointSpace {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRJointSpace"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `XRJointPose`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.XRJointPose`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct XrJointPose {
    _detected: (),
}

impl XrJointPose {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "XRJointPose"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `HTMLAllCollection`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.HTMLAllCollection`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct HtmlAllCollection {
    _detected: (),
}

impl HtmlAllCollection {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "HTMLAllCollection"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
