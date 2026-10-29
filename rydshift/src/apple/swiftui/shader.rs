// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUICore.Shader`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Shader"))]
pub struct Shader {
    pub(crate) absent: Absent,
}

impl Clone for Shader {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Shader {
    /// `SwiftUICore.Shader.function`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "function"))]
    pub fn function(&self) -> ShaderFunction {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Shader.function`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "function", set))]
    pub fn set_function(&mut self, value: &ShaderFunction) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Shader.arguments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arguments"))]
    pub fn arguments(&self) -> Vec<ShaderArgument> {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Shader.arguments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arguments", set))]
    pub fn set_arguments(&mut self, value: &[&ShaderArgument]) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Shader.dithersColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dithersColor"))]
    pub fn dithers_color(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Shader.dithersColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dithersColor", set))]
    pub fn set_dithers_color(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Shader.init(function:arguments:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(function:arguments:)"))]
    pub fn with_function_arguments(
        platform: Platform,
        function: &ShaderFunction,
        arguments: &[&ShaderArgument],
    ) -> Shader {
        let _ = (function, arguments);
        platform.never()
    }
}

/// `SwiftUICore.Shader.Argument`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Shader.Argument")
)]
pub struct ShaderArgument {
    pub(crate) absent: Absent,
}

impl Clone for ShaderArgument {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ShaderArgument {
    /// `SwiftUICore.Shader.Argument.float2(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "float2(_:)"))]
    pub fn float2_cg_point(platform: Platform, point: CgPoint) -> ShaderArgument {
        let _ = point;
        platform.never()
    }

    /// `SwiftUICore.Shader.Argument.float2(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "float2(_:)"))]
    pub fn float2_cg_size(platform: Platform, size: CgSize) -> ShaderArgument {
        let _ = size;
        platform.never()
    }

    /// `SwiftUICore.Shader.Argument.float2(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "float2(_:)"))]
    pub fn float2_cg_vector(platform: Platform, vector: CgVector) -> ShaderArgument {
        let _ = vector;
        platform.never()
    }

    /// `SwiftUICore.Shader.Argument.floatArray(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "floatArray(_:)"))]
    pub fn float_array(platform: Platform, array: &[f32]) -> ShaderArgument {
        let _ = array;
        platform.never()
    }

    /// `SwiftUICore.Shader.Argument.boundingRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "boundingRect"))]
    pub fn bounding_rect(platform: Platform) -> ShaderArgument {
        platform.never()
    }

    /// `SwiftUICore.Shader.Argument.color(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "color(_:)"))]
    pub fn color(platform: Platform, color: &Color) -> ShaderArgument {
        let _ = color;
        platform.never()
    }

    /// `SwiftUICore.Shader.Argument.colorArray(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "colorArray(_:)"))]
    pub fn color_array(platform: Platform, array: &[&Color]) -> ShaderArgument {
        let _ = array;
        platform.never()
    }

    /// `SwiftUICore.Shader.Argument.image(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "image(_:)"))]
    pub fn image(platform: Platform, image: &Image) -> ShaderArgument {
        let _ = image;
        platform.never()
    }

    /// `SwiftUICore.Shader.Argument.data(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "data(_:)"))]
    pub fn data(platform: Platform, data: &[u8]) -> ShaderArgument {
        let _ = data;
        platform.never()
    }
}

/// `SwiftUICore.ShaderFunction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.ShaderFunction")
)]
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
    /// `SwiftUICore.ShaderFunction.library`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "library"))]
    pub fn library(&self) -> ShaderLibrary {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ShaderFunction.library`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "library", set))]
    pub fn set_library(&mut self, value: &ShaderLibrary) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ShaderFunction.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ShaderFunction.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name", set))]
    pub fn set_name(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ShaderFunction.init(library:name:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(library:name:)"))]
    pub fn with_library_name(
        platform: Platform,
        library: &ShaderLibrary,
        name: &str,
    ) -> ShaderFunction {
        let _ = (library, name);
        platform.never()
    }

    /// `SwiftUICore.ShaderFunction.dynamicallyCall(withArguments:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dynamicallyCall(withArguments:)")
    )]
    pub fn dynamically_call(&self, args: &[&ShaderArgument]) -> Shader {
        let _ = args;
        match self.absent {}
    }
}

/// `SwiftUICore.ShaderLibrary`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.ShaderLibrary")
)]
pub struct ShaderLibrary {
    pub(crate) absent: Absent,
}

impl Clone for ShaderLibrary {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
