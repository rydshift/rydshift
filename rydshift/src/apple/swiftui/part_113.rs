// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ShaderUsageType {
    /// `SwiftUI.Shader.UsageType.shapeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shapeStyle"))]
    pub fn shape_style(platform: Platform) -> ShaderUsageType {
        platform.never()
    }

    /// `SwiftUI.Shader.UsageType.colorEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "colorEffect"))]
    pub fn color_effect(platform: Platform) -> ShaderUsageType {
        platform.never()
    }

    /// `SwiftUI.Shader.UsageType.distortionEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "distortionEffect"))]
    pub fn distortion_effect(platform: Platform) -> ShaderUsageType {
        platform.never()
    }

    /// `SwiftUI.Shader.UsageType.layerEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "layerEffect"))]
    pub fn layer_effect(platform: Platform) -> ShaderUsageType {
        platform.never()
    }

    /// `SwiftUI.Shader.UsageType.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.ShadowStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ShadowStyle"))]
pub struct ShadowStyle {
    pub(crate) absent: Absent,
}

impl Clone for ShadowStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ShadowStyle {
    /// `SwiftUI.ShadowStyle.drop(color:radius:x:y:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "drop(color:radius:x:y:)")
    )]
    pub fn drop(platform: Platform, color: &Color, radius: f64, x: f64, y: f64) -> ShadowStyle {
        let _ = (color, radius, x, y);
        platform.never()
    }

    /// `SwiftUI.ShadowStyle.inner(color:radius:x:y:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "inner(color:radius:x:y:)")
    )]
    pub fn inner(platform: Platform, color: &Color, radius: f64, x: f64, y: f64) -> ShadowStyle {
        let _ = (color, radius, x, y);
        platform.never()
    }
}

/// `SwiftUI.ShapeRole`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.ShapeRole"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ShapeRole {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fill"))]
    Fill,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "stroke"))]
    Stroke,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "separator"))]
    Separator,
}

/// `SwiftUI.SidebarAdaptableTabViewStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SidebarAdaptableTabViewStyle")
)]
pub struct SidebarAdaptableTabViewStyle {
    pub(crate) absent: Absent,
}

impl Clone for SidebarAdaptableTabViewStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SidebarAdaptableTabViewStyle {
    /// `SwiftUI.SidebarAdaptableTabViewStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> SidebarAdaptableTabViewStyle {
        platform.never()
    }
}

/// `SwiftUI.SidebarCommands`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.SidebarCommands"))]
pub struct SidebarCommands {
    pub(crate) absent: Absent,
}

impl Clone for SidebarCommands {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.SidebarCommands` to `SwiftUI.Commands`.
impl Commands for SidebarCommands {
    fn body(&self, main: MainThread) -> impl Commands {
        let _ = self.absent;
        main.never::<SomeCommands>()
    }
}

impl SidebarCommands {
    /// `SwiftUI.SidebarCommands.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> SidebarCommands {
        platform.never()
    }
}

/// `SwiftUI.SidebarListStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.SidebarListStyle"))]
pub struct SidebarListStyle {
    pub(crate) absent: Absent,
}

impl Clone for SidebarListStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SidebarListStyle {
    /// `SwiftUI.SidebarListStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> SidebarListStyle {
        platform.never()
    }
}

/// `SwiftUI.SidebarRowSize`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.SidebarRowSize"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum SidebarRowSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "small"))]
    Small,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "medium"))]
    Medium,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "large"))]
    Large,
}

/// `SwiftUI.SizeDependentTextVariant`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SizeDependentTextVariant")
)]
pub struct SizeDependentTextVariant {
    pub(crate) absent: Absent,
}

impl Clone for SizeDependentTextVariant {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.SlideTransition`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.SlideTransition"))]
pub struct SlideTransition {
    pub(crate) absent: Absent,
}

impl Clone for SlideTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SlideTransition {
    /// `SwiftUI.SlideTransition.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> SlideTransition {
        platform.never()
    }

    /// `SwiftUI.SlideTransition.body(content:phase:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "body(content:phase:)", main_actor)
    )]
    pub fn body(
        &self,
        main: MainThread,
        content: &PlaceholderContentView<SlideTransition>,
        phase: TransitionPhase,
    ) -> SomeView {
        let _ = (content, phase);
        main.never()
    }
}
