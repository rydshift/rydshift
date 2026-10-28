// What `geometry` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DomMatrixReadOnly {
    /// `DOMMatrixReadOnly.scale`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale"))]
    pub fn scale_with_scale_x_and_scale_y_and_scale_z_and_origin_x_and_origin_y_and_origin_z(
        &self,
        scale_x: f64,
        scale_y: f64,
        scale_z: f64,
        origin_x: f64,
        origin_y: f64,
        origin_z: f64,
    ) -> DomMatrix {
        let _ = (scale_x, scale_y, scale_z, origin_x, origin_y, origin_z);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.scaleNonUniform`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DOMMatrixReadOnly.scaleNonUniform`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scaleNonUniform"))]
    pub fn scale_non_uniform(
        &self,
        feature: crate::web::sys::features::DomMatrixReadOnlyScaleNonUniform,
    ) -> DomMatrix {
        let _ = feature;
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.scaleNonUniform`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DOMMatrixReadOnly.scaleNonUniform`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scaleNonUniform"))]
    pub fn scale_non_uniform_with_scale_x(
        &self,
        feature: crate::web::sys::features::DomMatrixReadOnlyScaleNonUniform,
        scale_x: f64,
    ) -> DomMatrix {
        let _ = (feature, scale_x);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.scaleNonUniform`.
    /// Shipped by Blink, Gecko, WebKit, not by every engine (browser-compat-data `api.DOMMatrixReadOnly.scaleNonUniform`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scaleNonUniform"))]
    pub fn scale_non_uniform_with_scale_x_and_scale_y(
        &self,
        feature: crate::web::sys::features::DomMatrixReadOnlyScaleNonUniform,
        scale_x: f64,
        scale_y: f64,
    ) -> DomMatrix {
        let _ = (feature, scale_x, scale_y);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.scale3d`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale3d"))]
    pub fn scale_3_d(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.scale3d`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale3d"))]
    pub fn scale_3_d_with_scale(&self, scale: f64) -> DomMatrix {
        let _ = scale;
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.scale3d`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale3d"))]
    pub fn scale_3_d_with_scale_and_origin_x(&self, scale: f64, origin_x: f64) -> DomMatrix {
        let _ = (scale, origin_x);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.scale3d`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale3d"))]
    pub fn scale_3_d_with_scale_and_origin_x_and_origin_y(
        &self,
        scale: f64,
        origin_x: f64,
        origin_y: f64,
    ) -> DomMatrix {
        let _ = (scale, origin_x, origin_y);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.scale3d`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale3d"))]
    pub fn scale_3_d_with_scale_and_origin_x_and_origin_y_and_origin_z(
        &self,
        scale: f64,
        origin_x: f64,
        origin_y: f64,
        origin_z: f64,
    ) -> DomMatrix {
        let _ = (scale, origin_x, origin_y, origin_z);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.rotate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotate"))]
    pub fn rotate(&self) -> DomMatrix {
        match self.absent {}
    }
}

impl DomMatrixReadOnly {
    /// `DOMMatrixReadOnly.rotate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotate"))]
    pub fn rotate_with_rot_x(&self, rot_x: f64) -> DomMatrix {
        let _ = rot_x;
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.rotate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotate"))]
    pub fn rotate_with_rot_x_and_rot_y(&self, rot_x: f64, rot_y: f64) -> DomMatrix {
        let _ = (rot_x, rot_y);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.rotate`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotate"))]
    pub fn rotate_with_rot_x_and_rot_y_and_rot_z(
        &self,
        rot_x: f64,
        rot_y: f64,
        rot_z: f64,
    ) -> DomMatrix {
        let _ = (rot_x, rot_y, rot_z);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.rotateFromVector`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateFromVector"))]
    pub fn rotate_from_vector(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.rotateFromVector`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateFromVector"))]
    pub fn rotate_from_vector_with_x(&self, x: f64) -> DomMatrix {
        let _ = x;
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.rotateFromVector`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateFromVector"))]
    pub fn rotate_from_vector_with_x_and_y(&self, x: f64, y: f64) -> DomMatrix {
        let _ = (x, y);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.rotateAxisAngle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateAxisAngle"))]
    pub fn rotate_axis_angle(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.rotateAxisAngle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateAxisAngle"))]
    pub fn rotate_axis_angle_with_x(&self, x: f64) -> DomMatrix {
        let _ = x;
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.rotateAxisAngle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateAxisAngle"))]
    pub fn rotate_axis_angle_with_x_and_y(&self, x: f64, y: f64) -> DomMatrix {
        let _ = (x, y);
        match self.absent {}
    }

    /// `DOMMatrixReadOnly.rotateAxisAngle`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateAxisAngle"))]
    pub fn rotate_axis_angle_with_x_and_y_and_z(&self, x: f64, y: f64, z: f64) -> DomMatrix {
        let _ = (x, y, z);
        match self.absent {}
    }
}
