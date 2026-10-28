// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebGLQuery`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLQuery).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLQuery"))]
pub struct WebGlQuery {
    pub(in crate::web::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlQuery {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlQuery {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlQuery {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlQuery {}

impl Handle for WebGlQuery {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlQuery {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLQuery"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLSampler`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLSampler).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLSampler"))]
pub struct WebGlSampler {
    pub(in crate::web::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlSampler {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlSampler {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlSampler {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlSampler {}

impl Handle for WebGlSampler {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlSampler {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLSampler"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLSync`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLSync).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLSync"))]
pub struct WebGlSync {
    pub(in crate::web::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlSync {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlSync {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlSync {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlSync {}

impl Handle for WebGlSync {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlSync {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLSync"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLTransformFeedback`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLTransformFeedback).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLTransformFeedback"))]
pub struct WebGlTransformFeedback {
    pub(in crate::web::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlTransformFeedback {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlTransformFeedback {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlTransformFeedback {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlTransformFeedback {}

impl Handle for WebGlTransformFeedback {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlTransformFeedback {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLTransformFeedback"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
