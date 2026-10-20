// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebGLBuffer`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLBuffer).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "WebGLBuffer"))]
pub struct WebGlBuffer {
    pub(in crate::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlBuffer {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlBuffer {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlBuffer {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlBuffer {}

impl Handle for WebGlBuffer {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlBuffer {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGLBuffer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLFramebuffer`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLFramebuffer).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "WebGLFramebuffer"))]
pub struct WebGlFramebuffer {
    pub(in crate::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlFramebuffer {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlFramebuffer {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlFramebuffer {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlFramebuffer {}

impl Handle for WebGlFramebuffer {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlFramebuffer {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGLFramebuffer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLProgram`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLProgram).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "WebGLProgram"))]
pub struct WebGlProgram {
    pub(in crate::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlProgram {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlProgram {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlProgram {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlProgram {}

impl Handle for WebGlProgram {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlProgram {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGLProgram"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLRenderbuffer`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLRenderbuffer).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "WebGLRenderbuffer"))]
pub struct WebGlRenderbuffer {
    pub(in crate::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlRenderbuffer {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlRenderbuffer {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlRenderbuffer {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlRenderbuffer {}

impl Handle for WebGlRenderbuffer {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlRenderbuffer {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGLRenderbuffer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
