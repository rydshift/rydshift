// What `ANGLE_instanced_arrays` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// `ANGLE_instanced_arrays`: [MDN](https://developer.mozilla.org/docs/Web/API/ANGLE_instanced_arrays).
/// Baseline widely available.
#[cfg_attr(rydshift, rydshift_tool::web(interface = "ANGLE_instanced_arrays"))]
pub struct AngleInstancedArrays {
    pub(in crate::web::sys) absent: Absent,
}

impl Clone for AngleInstancedArrays {
    #[cfg_attr(rydshift, rydshift_tool::web(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PartialEq for AngleInstancedArrays {
    #[cfg_attr(rydshift, rydshift_tool::web(same))]
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl Eq for AngleInstancedArrays {}

impl Handle for AngleInstancedArrays {
    #[cfg_attr(rydshift, rydshift_tool::web(upcast))]
    fn as_value(&self) -> &JsValue {
        match self.absent {}
    }
}

impl AngleInstancedArrays {
    /// `ANGLE_instanced_arrays.drawArraysInstancedANGLE`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawArraysInstancedANGLE"))]
    pub fn draw_arrays_instanced_angle(&self, mode: u32, first: i32, count: i32, primcount: i32) {
        let _ = (mode, first, count, primcount);
        match self.absent {}
    }

    /// `ANGLE_instanced_arrays.drawElementsInstancedANGLE`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "drawElementsInstancedANGLE"))]
    pub fn draw_elements_instanced_angle(
        &self,
        mode: u32,
        count: i32,
        type_: u32,
        offset: i64,
        primcount: i32,
    ) {
        let _ = (mode, count, type_, offset, primcount);
        match self.absent {}
    }

    /// `ANGLE_instanced_arrays.vertexAttribDivisorANGLE`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "vertexAttribDivisorANGLE"))]
    pub fn vertex_attrib_divisor_angle(&self, index: u32, divisor: u32) {
        let _ = (index, divisor);
        match self.absent {}
    }
}

impl AngleInstancedArrays {
    /// `ANGLE_instanced_arrays.VERTEX_ATTRIB_ARRAY_DIVISOR_ANGLE`.
    pub const VERTEX_ATTRIB_ARRAY_DIVISOR_ANGLE: u32 = 0x88FE;
}
