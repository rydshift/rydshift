// What `geometry` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl DomMatrix {
    /// `DOMMatrix.scaleSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scaleSelf"))]
    pub fn scale_self_with_scale_x_and_scale_y(&self, scale_x: f64, scale_y: f64) -> DomMatrix {
        let _ = (scale_x, scale_y);
        match self.absent {}
    }

    /// `DOMMatrix.scaleSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scaleSelf"))]
    pub fn scale_self_with_scale_x_and_scale_y_and_scale_z(
        &self,
        scale_x: f64,
        scale_y: f64,
        scale_z: f64,
    ) -> DomMatrix {
        let _ = (scale_x, scale_y, scale_z);
        match self.absent {}
    }

    /// `DOMMatrix.scaleSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scaleSelf"))]
    pub fn scale_self_with_scale_x_and_scale_y_and_scale_z_and_origin_x(
        &self,
        scale_x: f64,
        scale_y: f64,
        scale_z: f64,
        origin_x: f64,
    ) -> DomMatrix {
        let _ = (scale_x, scale_y, scale_z, origin_x);
        match self.absent {}
    }

    /// `DOMMatrix.scaleSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scaleSelf"))]
    pub fn scale_self_with_scale_x_and_scale_y_and_scale_z_and_origin_x_and_origin_y(
        &self,
        scale_x: f64,
        scale_y: f64,
        scale_z: f64,
        origin_x: f64,
        origin_y: f64,
    ) -> DomMatrix {
        let _ = (scale_x, scale_y, scale_z, origin_x, origin_y);
        match self.absent {}
    }

    /// `DOMMatrix.scaleSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scaleSelf"))]
    pub fn scale_self_with_scale_x_and_scale_y_and_scale_z_and_origin_x_and_origin_y_and_origin_z(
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

    /// `DOMMatrix.scale3dSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale3dSelf"))]
    pub fn scale_3_d_self(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrix.scale3dSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale3dSelf"))]
    pub fn scale_3_d_self_with_scale(&self, scale: f64) -> DomMatrix {
        let _ = scale;
        match self.absent {}
    }

    /// `DOMMatrix.scale3dSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale3dSelf"))]
    pub fn scale_3_d_self_with_scale_and_origin_x(&self, scale: f64, origin_x: f64) -> DomMatrix {
        let _ = (scale, origin_x);
        match self.absent {}
    }

    /// `DOMMatrix.scale3dSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale3dSelf"))]
    pub fn scale_3_d_self_with_scale_and_origin_x_and_origin_y(
        &self,
        scale: f64,
        origin_x: f64,
        origin_y: f64,
    ) -> DomMatrix {
        let _ = (scale, origin_x, origin_y);
        match self.absent {}
    }

    /// `DOMMatrix.scale3dSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "scale3dSelf"))]
    pub fn scale_3_d_self_with_scale_and_origin_x_and_origin_y_and_origin_z(
        &self,
        scale: f64,
        origin_x: f64,
        origin_y: f64,
        origin_z: f64,
    ) -> DomMatrix {
        let _ = (scale, origin_x, origin_y, origin_z);
        match self.absent {}
    }
}

impl DomMatrix {
    /// `DOMMatrix.rotateSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateSelf"))]
    pub fn rotate_self(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrix.rotateSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateSelf"))]
    pub fn rotate_self_with_rot_x(&self, rot_x: f64) -> DomMatrix {
        let _ = rot_x;
        match self.absent {}
    }

    /// `DOMMatrix.rotateSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateSelf"))]
    pub fn rotate_self_with_rot_x_and_rot_y(&self, rot_x: f64, rot_y: f64) -> DomMatrix {
        let _ = (rot_x, rot_y);
        match self.absent {}
    }

    /// `DOMMatrix.rotateSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateSelf"))]
    pub fn rotate_self_with_rot_x_and_rot_y_and_rot_z(
        &self,
        rot_x: f64,
        rot_y: f64,
        rot_z: f64,
    ) -> DomMatrix {
        let _ = (rot_x, rot_y, rot_z);
        match self.absent {}
    }

    /// `DOMMatrix.rotateFromVectorSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateFromVectorSelf"))]
    pub fn rotate_from_vector_self(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrix.rotateFromVectorSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateFromVectorSelf"))]
    pub fn rotate_from_vector_self_with_x(&self, x: f64) -> DomMatrix {
        let _ = x;
        match self.absent {}
    }

    /// `DOMMatrix.rotateFromVectorSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateFromVectorSelf"))]
    pub fn rotate_from_vector_self_with_x_and_y(&self, x: f64, y: f64) -> DomMatrix {
        let _ = (x, y);
        match self.absent {}
    }

    /// `DOMMatrix.rotateAxisAngleSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateAxisAngleSelf"))]
    pub fn rotate_axis_angle_self(&self) -> DomMatrix {
        match self.absent {}
    }

    /// `DOMMatrix.rotateAxisAngleSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateAxisAngleSelf"))]
    pub fn rotate_axis_angle_self_with_x(&self, x: f64) -> DomMatrix {
        let _ = x;
        match self.absent {}
    }

    /// `DOMMatrix.rotateAxisAngleSelf`.
    /// Baseline widely available.
    #[cfg_attr(rydshift, rydshift_tool::web(method = "rotateAxisAngleSelf"))]
    pub fn rotate_axis_angle_self_with_x_and_y(&self, x: f64, y: f64) -> DomMatrix {
        let _ = (x, y);
        match self.absent {}
    }
}
