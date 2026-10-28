// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebGLObject`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLObject).
/// Shipped by Blink, not by every engine (browser-compat-data `api.WebGLObject`).
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLObject"))]
pub struct WebGlObject {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebGlObject {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlObject {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlObject {}

impl Handle for WebGlObject {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlObject {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLObject"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLBuffer`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLBuffer).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLBuffer"))]
pub struct WebGlBuffer {
    pub(in crate::web::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlBuffer {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlBuffer {}

impl Handle for WebGlBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlBuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLBuffer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLFramebuffer`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLFramebuffer).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLFramebuffer"))]
pub struct WebGlFramebuffer {
    pub(in crate::web::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlFramebuffer {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlFramebuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlFramebuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlFramebuffer {}

impl Handle for WebGlFramebuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlFramebuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLFramebuffer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLProgram`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLProgram).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLProgram"))]
pub struct WebGlProgram {
    pub(in crate::web::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlProgram {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlProgram {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlProgram {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlProgram {}

impl Handle for WebGlProgram {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlProgram {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLProgram"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
