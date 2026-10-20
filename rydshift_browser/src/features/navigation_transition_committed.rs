//! The tokens of what not every engine ships, each from detecting it.
//!
//! Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
//! again; never edit it.

use crate::sys::{BeforeUnloadEvent, NavigationTransition, PopStateEvent, Window};

/// Proof that the scope has `NavigationTransition.committed`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NavigationTransition.committed`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigationTransitionCommitted {
    _detected: (),
}

impl NavigationTransitionCommitted {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "NavigationTransition.committed")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigateEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigateEvent {
    _detected: (),
}

impl NavigateEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigateEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigateEvent.canIntercept`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.canIntercept`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigateEventCanIntercept {
    _detected: (),
}

impl NavigateEventCanIntercept {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NavigateEvent.canIntercept"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigateEvent.hasUAVisualTransition`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.hasUAVisualTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigateEventHasUaVisualTransition {
    _detected: (),
}

impl NavigateEventHasUaVisualTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "NavigateEvent.hasUAVisualTransition")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigateEvent.sourceElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.sourceElement`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigateEventSourceElement {
    _detected: (),
}

impl NavigateEventSourceElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "NavigateEvent.sourceElement")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigateEvent.intercept`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.intercept`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigateEventIntercept {
    _detected: (),
}

impl NavigateEventIntercept {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NavigateEvent.intercept"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigateEvent.scroll`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigateEvent.scroll`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigateEventScroll {
    _detected: (),
}

impl NavigateEventScroll {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_member = "NavigateEvent.scroll"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationPrecommitController`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NavigationPrecommitController`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigationPrecommitController {
    _detected: (),
}

impl NavigationPrecommitController {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "NavigationPrecommitController")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationPrecommitController.addHandler`.
/// Shipped by Blink, Gecko, not by every engine (browser-compat-data `api.NavigationPrecommitController.addHandler`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigationPrecommitControllerAddHandler {
    _detected: (),
}

impl NavigationPrecommitControllerAddHandler {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "NavigationPrecommitController.addHandler")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationDestination`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationDestination`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigationDestination {
    _detected: (),
}

impl NavigationDestination {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "NavigationDestination"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `NavigationCurrentEntryChangeEvent`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.NavigationCurrentEntryChangeEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct NavigationCurrentEntryChangeEvent {
    _detected: (),
}

impl NavigationCurrentEntryChangeEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_global = "NavigationCurrentEntryChangeEvent")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PopStateEvent.hasUAVisualTransition`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.PopStateEvent.hasUAVisualTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PopStateEventHasUaVisualTransition {
    _detected: (),
}

impl PopStateEventHasUaVisualTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PopStateEvent.hasUAVisualTransition")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PageSwapEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageSwapEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PageSwapEvent {
    _detected: (),
}

impl PageSwapEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PageSwapEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PageSwapEvent.viewTransition`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageSwapEvent.viewTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PageSwapEventViewTransition {
    _detected: (),
}

impl PageSwapEventViewTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PageSwapEvent.viewTransition")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PageRevealEvent`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageRevealEvent`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PageRevealEvent {
    _detected: (),
}

impl PageRevealEvent {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift::host(detect_global = "PageRevealEvent"))]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `PageRevealEvent.viewTransition`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.PageRevealEvent.viewTransition`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct PageRevealEventViewTransition {
    _detected: (),
}

impl PageRevealEventViewTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "PageRevealEvent.viewTransition")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `BeforeUnloadEvent.returnValue`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.BeforeUnloadEvent.returnValue`).
#[cfg_attr(rydshift, rydshift::host(token))]
#[derive(Clone, Copy, Debug)]
pub struct BeforeUnloadEventReturnValue {
    _detected: (),
}

impl BeforeUnloadEventReturnValue {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift::host(detect_member = "BeforeUnloadEvent.returnValue")
    )]
    pub fn detect(scope: &Window) -> Option<Self> {
        match scope.absent {}
    }
}
