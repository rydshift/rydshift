// What `pointerlock` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl Document {
    /// `Document.onpointerlockchange`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pointerlockchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpointerlockchange"))]
    pub fn onpointerlockchange(
        &self,
        feature: crate::web::sys::features::DocumentOnpointerlockchange,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onpointerlockchange`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pointerlockchange_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpointerlockchange"))]
    pub fn set_onpointerlockchange(
        &self,
        feature: crate::web::sys::features::DocumentOnpointerlockchange,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.onpointerlockerror`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pointerlockerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "onpointerlockerror"))]
    pub fn onpointerlockerror(
        &self,
        feature: crate::web::sys::features::DocumentOnpointerlockerror,
    ) -> JsValue {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.onpointerlockerror`, written.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pointerlockerror_event`).
    #[cfg_attr(rydshift, rydshift_tool::web(setter = "onpointerlockerror"))]
    pub fn set_onpointerlockerror(
        &self,
        feature: crate::web::sys::features::DocumentOnpointerlockerror,
        value: Option<&JsFunction>,
    ) {
        let _ = (feature, value);
        match self.absent {}
    }

    /// `Document.exitPointerLock`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.exitPointerLock`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "exitPointerLock"))]
    pub fn exit_pointer_lock(&self, feature: crate::web::sys::features::DocumentExitPointerLock) {
        let _ = feature;
        match self.absent {}
    }

    /// `Document.pointerLockElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Document.pointerLockElement`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pointerLockElement"))]
    pub fn pointer_lock_element(
        &self,
        feature: crate::web::sys::features::DocumentPointerLockElement,
    ) -> Option<Element> {
        let _ = feature;
        match self.absent {}
    }
}

impl ShadowRoot {
    /// `ShadowRoot.pointerLockElement`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.ShadowRoot.pointerLockElement`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "pointerLockElement"))]
    pub fn pointer_lock_element(
        &self,
        feature: crate::web::sys::features::ShadowRootPointerLockElement,
    ) -> Option<Element> {
        let _ = feature;
        match self.absent {}
    }
}

impl Element {
    /// `Element.requestPointerLock`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.requestPointerLock`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestPointerLock", throws, promise)
    )]
    pub fn request_pointer_lock(
        &self,
        feature: crate::web::sys::features::ElementRequestPointerLock,
    ) -> Promised<Result<(), JsError>> {
        let _ = feature;
        match self.absent {}
    }

    /// `Element.requestPointerLock`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.Element.requestPointerLock`).
    #[cfg_attr(
        rydshift,
        rydshift_tool::web(method = "requestPointerLock", throws, promise)
    )]
    pub fn request_pointer_lock_with_options(
        &self,
        feature: crate::web::sys::features::ElementRequestPointerLock,
        options: &PointerLockOptions,
    ) -> Promised<Result<(), JsError>> {
        let _ = (feature, options);
        match self.absent {}
    }
}

impl MouseEvent {
    /// `MouseEvent.movementX`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.movementX`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "movementX"))]
    pub fn movement_x(&self, feature: crate::web::sys::features::MouseEventMovementX) -> f64 {
        let _ = feature;
        match self.absent {}
    }

    /// `MouseEvent.movementY`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.MouseEvent.movementY`).
    #[cfg_attr(rydshift, rydshift_tool::web(getter = "movementY"))]
    pub fn movement_y(&self, feature: crate::web::sys::features::MouseEventMovementY) -> f64 {
        let _ = feature;
        match self.absent {}
    }
}

/// The dictionary `PointerLockOptions`.
#[cfg_attr(rydshift, rydshift_tool::web(dictionary))]
#[derive(Clone, Default)]
pub struct PointerLockOptions {
    /// Only some engines read it, which nothing detects: one that does not ignores it.
    #[cfg_attr(rydshift, rydshift_tool::web(member = "unadjustedMovement"))]
    pub unadjusted_movement: Option<bool>,
}
