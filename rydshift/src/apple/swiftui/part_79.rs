// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ProjectionTransform {
    /// `SwiftUICore.ProjectionTransform.m11`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m11"))]
    pub fn m11(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ProjectionTransform.m11`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m11", set))]
    pub fn set_m11(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ProjectionTransform.m12`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m12"))]
    pub fn m12(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ProjectionTransform.m12`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m12", set))]
    pub fn set_m12(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ProjectionTransform.m13`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m13"))]
    pub fn m13(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ProjectionTransform.m13`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m13", set))]
    pub fn set_m13(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ProjectionTransform.m21`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m21"))]
    pub fn m21(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ProjectionTransform.m21`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m21", set))]
    pub fn set_m21(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ProjectionTransform.m22`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m22"))]
    pub fn m22(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ProjectionTransform.m22`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m22", set))]
    pub fn set_m22(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl ProjectionTransform {
    /// `SwiftUICore.ProjectionTransform.m23`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m23"))]
    pub fn m23(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ProjectionTransform.m23`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m23", set))]
    pub fn set_m23(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ProjectionTransform.m31`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m31"))]
    pub fn m31(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ProjectionTransform.m31`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m31", set))]
    pub fn set_m31(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ProjectionTransform.m32`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m32"))]
    pub fn m32(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ProjectionTransform.m32`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m32", set))]
    pub fn set_m32(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ProjectionTransform.m33`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m33"))]
    pub fn m33(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ProjectionTransform.m33`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m33", set))]
    pub fn set_m33(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ProjectionTransform.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ProjectionTransform {
        platform.never()
    }

    /// `SwiftUICore.ProjectionTransform.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new_cg_affine_transform(
        platform: Platform,
        m: CgAffineTransform,
    ) -> ProjectionTransform {
        let _ = m;
        platform.never()
    }
}

impl ProjectionTransform {
    /// `SwiftUICore.ProjectionTransform.isIdentity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isIdentity"))]
    pub fn is_identity(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.ProjectionTransform.isAffine`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAffine"))]
    pub fn is_affine(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.ProjectionTransform.invert()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invert()"))]
    pub fn invert(&mut self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.ProjectionTransform.inverted()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "inverted()"))]
    pub fn inverted(&self) -> ProjectionTransform {
        match self.absent {}
    }

    /// `SwiftUICore.ProjectionTransform.concatenating(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "concatenating(_:)"))]
    pub fn concatenating(&self, rhs: &ProjectionTransform) -> ProjectionTransform {
        let _ = rhs;
        match self.absent {}
    }
}

/// `SwiftUICore.Prominence`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.Prominence"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Prominence {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "increased"))]
    Increased,
}

/// `SwiftUI.ProminentDetailNavigationSplitViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ProminentDetailNavigationSplitViewStyle")
)]
pub struct ProminentDetailNavigationSplitViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for ProminentDetailNavigationSplitViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ProminentDetailNavigationSplitViewStyle {
    /// `SwiftUI.ProminentDetailNavigationSplitViewStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> ProminentDetailNavigationSplitViewStyle {
        main.never()
    }
}
