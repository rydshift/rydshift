// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ShaderLibrary {
    /// `SwiftUICore.ShaderLibrary.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> ShaderLibrary {
        platform.never()
    }

    /// `SwiftUICore.ShaderLibrary.bundle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "bundle(_:)"))]
    pub fn bundle(platform: Platform, bundle: &Bundle) -> ShaderLibrary {
        let _ = bundle;
        platform.never()
    }

    /// `SwiftUICore.ShaderLibrary.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> ShaderLibrary {
        let _ = data;
        platform.never()
    }

    /// `SwiftUICore.ShaderLibrary.init(url:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:)"))]
    pub fn with_url(platform: Platform, url: &Url) -> ShaderLibrary {
        let _ = url;
        platform.never()
    }

    /// `SwiftUICore.ShaderLibrary.subscript(dynamicMember:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(subscript = "subscript(dynamicMember:)")
    )]
    pub fn get(&self, name: &str) -> ShaderFunction {
        let _ = name;
        match self.absent {}
    }
}

/// `SwiftUICore.Shader.UsageType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Shader.UsageType")
)]
pub struct ShaderUsageType {
    pub(crate) absent: Absent,
}

impl Clone for ShaderUsageType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ShaderUsageType {
    /// `SwiftUICore.Shader.UsageType.shapeStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shapeStyle"))]
    pub fn shape_style(platform: Platform) -> ShaderUsageType {
        platform.never()
    }

    /// `SwiftUICore.Shader.UsageType.colorEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "colorEffect"))]
    pub fn color_effect(platform: Platform) -> ShaderUsageType {
        platform.never()
    }

    /// `SwiftUICore.Shader.UsageType.distortionEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "distortionEffect"))]
    pub fn distortion_effect(platform: Platform) -> ShaderUsageType {
        platform.never()
    }

    /// `SwiftUICore.Shader.UsageType.layerEffect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "layerEffect"))]
    pub fn layer_effect(platform: Platform) -> ShaderUsageType {
        platform.never()
    }

    /// `SwiftUICore.Shader.UsageType.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.ShadowStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.ShadowStyle"))]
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
    /// `SwiftUICore.ShadowStyle.drop(color:radius:x:y:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "drop(color:radius:x:y:)")
    )]
    pub fn drop(platform: Platform, color: &Color, radius: f64, x: f64, y: f64) -> ShadowStyle {
        let _ = (color, radius, x, y);
        platform.never()
    }

    /// `SwiftUICore.ShadowStyle.inner(color:radius:x:y:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "inner(color:radius:x:y:)")
    )]
    pub fn inner(platform: Platform, color: &Color, radius: f64, x: f64, y: f64) -> ShadowStyle {
        let _ = (color, radius, x, y);
        platform.never()
    }
}

/// `SwiftUICore.ShapeRole`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.ShapeRole"))]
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
