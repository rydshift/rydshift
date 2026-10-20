// What `webgl1` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebGLShader`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLShader).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "WebGLShader"))]
pub struct WebGlShader {
    pub(in crate::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlShader {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlShader {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlShader {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlShader {}

impl Handle for WebGlShader {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlShader {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGLShader"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLTexture`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLTexture).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "WebGLTexture"))]
pub struct WebGlTexture {
    pub(in crate::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlTexture {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlTexture {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlTexture {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlTexture {}

impl Handle for WebGlTexture {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlTexture {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGLTexture"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLUniformLocation`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLUniformLocation).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "WebGLUniformLocation"))]
pub struct WebGlUniformLocation {
    pub(in crate::sys) absent: Absent,
}

impl Clone for WebGlUniformLocation {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlUniformLocation {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlUniformLocation {}

impl Handle for WebGlUniformLocation {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlUniformLocation {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGLUniformLocation"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

/// `WebGLActiveInfo`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLActiveInfo).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift::host(interface = "WebGLActiveInfo"))]
pub struct WebGlActiveInfo {
    pub(in crate::sys) absent: Absent,
}

impl Clone for WebGlActiveInfo {
    #[cfg_attr(rydshift, rydshift::host(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlActiveInfo {
    #[cfg_attr(rydshift, rydshift::host(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlActiveInfo {}

impl Handle for WebGlActiveInfo {
    #[cfg_attr(rydshift, rydshift::host(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl Interface for WebGlActiveInfo {
    #[cfg_attr(rydshift, rydshift::host(instance_of = "WebGLActiveInfo"))]
    fn from_value(value: &JsValue) -> Option<Self> {
        value.absent()
    }
}

impl WebGlActiveInfo {
    /// `WebGLActiveInfo.size`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "size"))]
    pub fn size(&self) -> i32 {
        match self.absent {}
    }

    /// `WebGLActiveInfo.type`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "type"))]
    pub fn type_(&self) -> u32 {
        match self.absent {}
    }

    /// `WebGLActiveInfo.name`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift::host(getter = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }
}
