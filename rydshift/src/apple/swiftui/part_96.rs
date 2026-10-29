// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ProjectionTransform {
    /// `SwiftUI.ProjectionTransform.m23`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m23"))]
    pub fn m23(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.ProjectionTransform.m23`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m23", set))]
    pub fn set_m23(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ProjectionTransform.m31`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m31"))]
    pub fn m31(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.ProjectionTransform.m31`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m31", set))]
    pub fn set_m31(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ProjectionTransform.m32`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m32"))]
    pub fn m32(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.ProjectionTransform.m32`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m32", set))]
    pub fn set_m32(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ProjectionTransform.m33`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m33"))]
    pub fn m33(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.ProjectionTransform.m33`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "m33", set))]
    pub fn set_m33(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ProjectionTransform.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ProjectionTransform {
        platform.never()
    }

    /// `SwiftUI.ProjectionTransform.init(_:)`.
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
    /// `SwiftUI.ProjectionTransform.isIdentity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isIdentity"))]
    pub fn is_identity(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.ProjectionTransform.isAffine`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAffine"))]
    pub fn is_affine(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.ProjectionTransform.invert()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invert()"))]
    pub fn invert(&mut self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.ProjectionTransform.inverted()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "inverted()"))]
    pub fn inverted(&self) -> ProjectionTransform {
        match self.absent {}
    }

    /// `SwiftUI.ProjectionTransform.concatenating(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "concatenating(_:)"))]
    pub fn concatenating(&self, rhs: &ProjectionTransform) -> ProjectionTransform {
        let _ = rhs;
        match self.absent {}
    }
}

/// `SwiftUI.Prominence`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.Prominence"))]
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

    /// `SwiftUI.ProminentDetailNavigationSplitViewStyle.makeBody(configuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "makeBody(configuration:)", main_actor)
    )]
    pub fn make_body(
        &self,
        main: MainThread,
        configuration: &NavigationSplitViewStyleConfiguration,
    ) -> SomeView {
        let _ = configuration;
        main.never()
    }
}

/// `SwiftUI.ProposedViewSize`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ProposedViewSize"))]
pub struct ProposedViewSize {
    pub(crate) absent: Absent,
}

impl Clone for ProposedViewSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ProposedViewSize {
    /// `SwiftUI.ProposedViewSize.zero`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zero"))]
    pub fn zero(platform: Platform) -> ProposedViewSize {
        platform.never()
    }

    /// `SwiftUI.ProposedViewSize.unspecified`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unspecified"))]
    pub fn unspecified(platform: Platform) -> ProposedViewSize {
        platform.never()
    }

    /// `SwiftUI.ProposedViewSize.infinity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "infinity"))]
    pub fn infinity(platform: Platform) -> ProposedViewSize {
        platform.never()
    }

    /// `SwiftUI.ProposedViewSize.init(width:height:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(width:height:)",
            measured = "width",
            measured = "height"
        )
    )]
    pub fn with_width_height(
        platform: Platform,
        width: Option<f64>,
        height: Option<f64>,
    ) -> ProposedViewSize {
        let _ = (width, height);
        platform.never()
    }

    /// `SwiftUI.ProposedViewSize.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, size: CgSize) -> ProposedViewSize {
        let _ = size;
        platform.never()
    }

    /// `SwiftUI.ProposedViewSize.replacingUnspecifiedDimensions(by:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replacingUnspecifiedDimensions(by:)")
    )]
    pub fn replacing_unspecified_dimensions(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }
}
