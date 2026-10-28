// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebGLRenderbuffer`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLRenderbuffer).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLRenderbuffer"))]
pub struct WebGlRenderbuffer {
    pub(in crate::web::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlRenderbuffer {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlRenderbuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlRenderbuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlRenderbuffer {}

impl Handle for WebGlRenderbuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlRenderbuffer {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLRenderbuffer"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLShader`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLShader).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLShader"))]
pub struct WebGlShader {
    pub(in crate::web::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlShader {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlShader {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlShader {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlShader {}

impl Handle for WebGlShader {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlShader {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLShader"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLTexture`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLTexture).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLTexture"))]
pub struct WebGlTexture {
    pub(in crate::web::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlTexture {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlTexture {}

impl Handle for WebGlTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlTexture {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLTexture"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLUniformLocation`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLUniformLocation).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLUniformLocation"))]
pub struct WebGlUniformLocation {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for WebGlUniformLocation {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlUniformLocation {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlUniformLocation {}

impl Handle for WebGlUniformLocation {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlUniformLocation {
    #[cfg_attr(rydshift, rydshift_tool::web(instance_of = "WebGLUniformLocation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}
