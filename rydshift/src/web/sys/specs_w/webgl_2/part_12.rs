// What `webgl2` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.deleteSampler`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteSampler"))]
    pub fn delete_sampler(&self, sampler: Option<&WebGlSampler>) {
        let _ = sampler;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.isSampler`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isSampler"))]
    pub fn is_sampler(&self, sampler: Option<&WebGlSampler>) -> bool {
        let _ = sampler;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bindSampler`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bindSampler"))]
    pub fn bind_sampler(&self, unit: u32, sampler: Option<&WebGlSampler>) {
        let _ = (unit, sampler);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.samplerParameteri`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "samplerParameteri"))]
    pub fn sampler_parameteri(&self, sampler: &WebGlSampler, pname: u32, param: i32) {
        let _ = (sampler, pname, param);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.samplerParameterf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "samplerParameterf"))]
    pub fn sampler_parameterf(&self, sampler: &WebGlSampler, pname: u32, param: f32) {
        let _ = (sampler, pname, param);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getSamplerParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSamplerParameter"))]
    pub fn get_sampler_parameter(&self, sampler: &WebGlSampler, pname: u32) -> JsValue {
        let _ = (sampler, pname);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.fenceSync`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "fenceSync"))]
    pub fn fence_sync(&self, condition: u32, flags: u32) -> Option<WebGlSync> {
        let _ = (condition, flags);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.isSync`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isSync"))]
    pub fn is_sync(&self, sync: Option<&WebGlSync>) -> bool {
        let _ = sync;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.deleteSync`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteSync"))]
    pub fn delete_sync(&self, sync: Option<&WebGlSync>) {
        let _ = sync;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.clientWaitSync`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "clientWaitSync"))]
    pub fn client_wait_sync(&self, sync: &WebGlSync, flags: u32, timeout: u64) -> u32 {
        let _ = (sync, flags, timeout);
        match self.absent {}
    }
}

impl WebGl2RenderingContext {
    /// `WebGL2RenderingContext.waitSync`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "waitSync"))]
    pub fn wait_sync(&self, sync: &WebGlSync, flags: u32, timeout: i64) {
        let _ = (sync, flags, timeout);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getSyncParameter`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getSyncParameter"))]
    pub fn get_sync_parameter(&self, sync: &WebGlSync, pname: u32) -> JsValue {
        let _ = (sync, pname);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.createTransformFeedback`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "createTransformFeedback"))]
    pub fn create_transform_feedback(&self) -> WebGlTransformFeedback {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.deleteTransformFeedback`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "deleteTransformFeedback"))]
    pub fn delete_transform_feedback(&self, tf: Option<&WebGlTransformFeedback>) {
        let _ = tf;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.isTransformFeedback`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "isTransformFeedback"))]
    pub fn is_transform_feedback(&self, tf: Option<&WebGlTransformFeedback>) -> bool {
        let _ = tf;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.bindTransformFeedback`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "bindTransformFeedback"))]
    pub fn bind_transform_feedback(&self, target: u32, tf: Option<&WebGlTransformFeedback>) {
        let _ = (target, tf);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.beginTransformFeedback`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "beginTransformFeedback"))]
    pub fn begin_transform_feedback(&self, primitive_mode: u32) {
        let _ = primitive_mode;
        match self.absent {}
    }

    /// `WebGL2RenderingContext.endTransformFeedback`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "endTransformFeedback"))]
    pub fn end_transform_feedback(&self) {
        match self.absent {}
    }

    /// `WebGL2RenderingContext.transformFeedbackVaryings`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "transformFeedbackVaryings"))]
    pub fn transform_feedback_varyings(
        &self,
        program: &WebGlProgram,
        varyings: &[&str],
        buffer_mode: u32,
    ) {
        let _ = (program, varyings, buffer_mode);
        match self.absent {}
    }

    /// `WebGL2RenderingContext.getTransformFeedbackVarying`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "getTransformFeedbackVarying"))]
    pub fn get_transform_feedback_varying(
        &self,
        program: &WebGlProgram,
        index: u32,
    ) -> Option<WebGlActiveInfo> {
        let _ = (program, index);
        match self.absent {}
    }
}
