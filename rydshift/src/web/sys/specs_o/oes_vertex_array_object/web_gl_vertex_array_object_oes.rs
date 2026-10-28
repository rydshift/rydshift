// What `OES_vertex_array_object` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `WebGLVertexArrayObjectOES`: [MDN](https://developer.mozilla.org/docs/Web/API/WebGLVertexArrayObjectOES).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "WebGLVertexArrayObjectOES"))]
pub struct WebGlVertexArrayObjectOes {
    pub(in crate::web::sys) parent: WebGlObject,
}

impl std::ops::Deref for WebGlVertexArrayObjectOes {
    type Target = WebGlObject;

    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn deref(&self) -> &WebGlObject {
        &self.parent
    }
}

impl Clone for WebGlVertexArrayObjectOes {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for WebGlVertexArrayObjectOes {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for WebGlVertexArrayObjectOes {}

impl Handle for WebGlVertexArrayObjectOes {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

/// `OES_vertex_array_object`: [MDN](https://developer.mozilla.org/docs/Web/API/OES_vertex_array_object).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "OES_vertex_array_object"))]
pub struct OesVertexArrayObject {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for OesVertexArrayObject {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for OesVertexArrayObject {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for OesVertexArrayObject {}

impl Handle for OesVertexArrayObject {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl OesVertexArrayObject {
    /// `OES_vertex_array_object.createVertexArrayOES`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createVertexArrayOES"))]
    pub fn create_vertex_array_oes(&self) -> WebGlVertexArrayObjectOes {
        match self.absent {}
    }

    /// `OES_vertex_array_object.deleteVertexArrayOES`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteVertexArrayOES"))]
    pub fn delete_vertex_array_oes(&self, array_object: Option<&WebGlVertexArrayObjectOes>) {
        let _ = array_object;
        match self.absent {}
    }

    /// `OES_vertex_array_object.isVertexArrayOES`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isVertexArrayOES"))]
    pub fn is_vertex_array_oes(&self, array_object: Option<&WebGlVertexArrayObjectOes>) -> bool {
        let _ = array_object;
        match self.absent {}
    }

    /// `OES_vertex_array_object.bindVertexArrayOES`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bindVertexArrayOES"))]
    pub fn bind_vertex_array_oes(&self, array_object: Option<&WebGlVertexArrayObjectOes>) {
        let _ = array_object;
        match self.absent {}
    }
}

impl OesVertexArrayObject {
    /// `OES_vertex_array_object.VERTEX_ARRAY_BINDING_OES`.
    pub const VERTEX_ARRAY_BINDING_OES: u32 = 0x85B5;
}
