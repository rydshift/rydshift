// The tokens of what not every engine ships, each from detecting it.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// Proof that the scope has `ShadowRoot.getHTML`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.getHTML`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ShadowRootGetHtml {
    _detected: (),
}

impl ShadowRootGetHtml {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "ShadowRoot.getHTML"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.customElementRegistry`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.customElementRegistry`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ShadowRootCustomElementRegistry {
    _detected: (),
}

impl ShadowRootCustomElementRegistry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ShadowRoot.customElementRegistry")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.fullscreenElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.fullscreenElement`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ShadowRootFullscreenElement {
    _detected: (),
}

impl ShadowRootFullscreenElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ShadowRoot.fullscreenElement")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.pictureInPictureElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.pictureInPictureElement`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ShadowRootPictureInPictureElement {
    _detected: (),
}

impl ShadowRootPictureInPictureElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ShadowRoot.pictureInPictureElement")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `ShadowRoot.pointerLockElement`.
/// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.pointerLockElement`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ShadowRootPointerLockElement {
    _detected: (),
}

impl ShadowRootPointerLockElement {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "ShadowRoot.pointerLockElement")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.customElementRegistry`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Element.customElementRegistry`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementCustomElementRegistry {
    _detected: (),
}

impl ElementCustomElementRegistry {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.customElementRegistry")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.pseudo`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Element.pseudo`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementPseudo {
    _detected: (),
}

impl ElementPseudo {
    /// The token, if `scope` has the feature.
    #[cfg_attr(rydshift, rydshift_tool::web(detect_member = "Element.pseudo"))]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.computedStyleMap`.
/// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.Element.computedStyleMap`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementComputedStyleMap {
    _detected: (),
}

impl ElementComputedStyleMap {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.computedStyleMap")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.startViewTransition`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Element.startViewTransition`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementStartViewTransition {
    _detected: (),
}

impl ElementStartViewTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.startViewTransition")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}

/// Proof that the scope has `Element.activeViewTransition`.
/// Shipped by Blink, not by every engine (browser-compat-data `api.Element.activeViewTransition`).
#[cfg_attr(rydshift, rydshift_tool::web(token))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ElementActiveViewTransition {
    _detected: (),
}

impl ElementActiveViewTransition {
    /// The token, if `scope` has the feature.
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(detect_member = "Element.activeViewTransition")
    )]
    pub fn detect(scope: &crate::web::sys::Window) -> Option<Self> {
        match scope.absent {}
    }
}
