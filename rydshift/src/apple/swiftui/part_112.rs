// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ShaderArgument {
    /// `SwiftUI.Shader.Argument.float2(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "float2(_:)"))]
    pub fn float2_cg_point(platform: Platform, point: CgPoint) -> ShaderArgument {
        let _ = point;
        platform.never()
    }

    /// `SwiftUI.Shader.Argument.float2(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "float2(_:)"))]
    pub fn float2_cg_size(platform: Platform, size: CgSize) -> ShaderArgument {
        let _ = size;
        platform.never()
    }

    /// `SwiftUI.Shader.Argument.float2(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "float2(_:)"))]
    pub fn float2_cg_vector(platform: Platform, vector: CgVector) -> ShaderArgument {
        let _ = vector;
        platform.never()
    }

    /// `SwiftUI.Shader.Argument.floatArray(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "floatArray(_:)"))]
    pub fn float_array(platform: Platform, array: &[f32]) -> ShaderArgument {
        let _ = array;
        platform.never()
    }

    /// `SwiftUI.Shader.Argument.boundingRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "boundingRect"))]
    pub fn bounding_rect(platform: Platform) -> ShaderArgument {
        platform.never()
    }

    /// `SwiftUI.Shader.Argument.color(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "color(_:)"))]
    pub fn color(platform: Platform, color: &Color) -> ShaderArgument {
        let _ = color;
        platform.never()
    }

    /// `SwiftUI.Shader.Argument.colorArray(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "colorArray(_:)"))]
    pub fn color_array(platform: Platform, array: &[&Color]) -> ShaderArgument {
        let _ = array;
        platform.never()
    }

    /// `SwiftUI.Shader.Argument.image(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "image(_:)"))]
    pub fn image(platform: Platform, image: &Image) -> ShaderArgument {
        let _ = image;
        platform.never()
    }

    /// `SwiftUI.Shader.Argument.data(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "data(_:)"))]
    pub fn data(platform: Platform, data: &[u8]) -> ShaderArgument {
        let _ = data;
        platform.never()
    }
}

/// `SwiftUI.ShaderFunction`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ShaderFunction"))]
pub struct ShaderFunction {
    pub(crate) absent: Absent,
}

impl Clone for ShaderFunction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ShaderFunction {
    /// `SwiftUI.ShaderFunction.library`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "library"))]
    pub fn library(&self) -> ShaderLibrary {
        match self.absent {}
    }

    /// Sets `SwiftUI.ShaderFunction.library`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "library", set))]
    pub fn set_library(&mut self, value: &ShaderLibrary) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ShaderFunction.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// Sets `SwiftUI.ShaderFunction.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.ShaderFunction.init(library:name:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(library:name:)"))]
    pub fn with_library_name(
        platform: Platform,
        library: &ShaderLibrary,
        name: &str,
    ) -> ShaderFunction {
        let _ = (library, name);
        platform.never()
    }

    /// `SwiftUI.ShaderFunction.dynamicallyCall(withArguments:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dynamicallyCall(withArguments:)")
    )]
    pub fn dynamically_call(&self, args: &[&ShaderArgument]) -> Shader {
        let _ = args;
        match self.absent {}
    }
}

/// `SwiftUI.ShaderLibrary`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ShaderLibrary"))]
pub struct ShaderLibrary {
    pub(crate) absent: Absent,
}

impl Clone for ShaderLibrary {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ShaderLibrary {
    /// `SwiftUI.ShaderLibrary.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> ShaderLibrary {
        platform.never()
    }

    /// `SwiftUI.ShaderLibrary.bundle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "bundle(_:)"))]
    pub fn bundle(platform: Platform, bundle: &Bundle) -> ShaderLibrary {
        let _ = bundle;
        platform.never()
    }

    /// `SwiftUI.ShaderLibrary.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> ShaderLibrary {
        let _ = data;
        platform.never()
    }

    /// `SwiftUI.ShaderLibrary.init(url:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:)"))]
    pub fn with_url(platform: Platform, url: &Url) -> ShaderLibrary {
        let _ = url;
        platform.never()
    }

    /// `SwiftUI.ShaderLibrary.subscript(dynamicMember:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(subscript = "subscript(dynamicMember:)")
    )]
    pub fn get(&self, name: &str) -> ShaderFunction {
        let _ = name;
        match self.absent {}
    }
}

/// `SwiftUI.Shader.UsageType`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Shader.UsageType"))]
pub struct ShaderUsageType {
    pub(crate) absent: Absent,
}

impl Clone for ShaderUsageType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
