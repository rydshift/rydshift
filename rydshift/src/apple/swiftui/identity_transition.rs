// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.IdentityTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.IdentityTransition")
)]
pub struct IdentityTransition {
    pub(crate) absent: Absent,
}

impl Clone for IdentityTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl IdentityTransition {
    /// `SwiftUI.IdentityTransition.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> IdentityTransition {
        platform.never()
    }

    /// `SwiftUI.IdentityTransition.body(content:phase:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "body(content:phase:)", main_actor)
    )]
    pub fn body(
        &self,
        main: MainThread,
        content: &PlaceholderContentView<IdentityTransition>,
        phase: TransitionPhase,
    ) -> PlaceholderContentView<IdentityTransition> {
        let _ = (content, phase);
        main.never()
    }

    /// `SwiftUI.IdentityTransition.properties`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "properties", main_actor)
    )]
    pub fn properties(main: MainThread) -> TransitionProperties {
        main.never()
    }
}

/// `SwiftUI.Image`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Image"))]
pub struct Image {
    pub(crate) absent: Absent,
}

impl Clone for Image {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.Image` to `SwiftUI.View`.
impl View for Image {
    fn body(&self, main: MainThread) -> impl View {
        let _ = self.absent;
        main.never::<SomeView>()
    }
}

impl Image {
    /// `SwiftUI.Image.resizable(capInsets:resizingMode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "resizable(capInsets:resizingMode:)")
    )]
    pub fn resizable(&self, cap_insets: &EdgeInsets, resizing_mode: ImageResizingMode) -> Image {
        let _ = (cap_insets, resizing_mode);
        match self.absent {}
    }

    /// `SwiftUI.Image.interpolation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "interpolation(_:)"))]
    pub fn interpolation(&self, interpolation: ImageInterpolation) -> Image {
        let _ = interpolation;
        match self.absent {}
    }

    /// `SwiftUI.Image.antialiased(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "antialiased(_:)"))]
    pub fn antialiased(&self, is_antialiased: bool) -> Image {
        let _ = is_antialiased;
        match self.absent {}
    }

    /// `SwiftUI.Image.symbolRenderingMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "symbolRenderingMode(_:)"))]
    pub fn symbol_rendering_mode(&self, mode: Option<&SymbolRenderingMode>) -> Image {
        let _ = mode;
        match self.absent {}
    }

    /// `SwiftUI.Image.init(_:scale:orientation:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:scale:orientation:label:)")
    )]
    pub fn with_scale_orientation_label(
        platform: Platform,
        cg_image: &CgImage,
        scale: f64,
        orientation: ImageOrientation,
        label: &Text,
    ) -> Image {
        let _ = (cg_image, scale, orientation, label);
        platform.never()
    }

    /// `SwiftUI.Image.init(decorative:scale:orientation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(decorative:scale:orientation:)")
    )]
    pub fn with_decorative_scale_orientation(
        platform: Platform,
        cg_image: &CgImage,
        scale: f64,
        orientation: ImageOrientation,
    ) -> Image {
        let _ = (cg_image, scale, orientation);
        platform.never()
    }

    /// `SwiftUI.Image.renderingMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "renderingMode(_:)"))]
    pub fn rendering_mode(&self, rendering_mode: Option<ImageTemplateRenderingMode>) -> Image {
        let _ = rendering_mode;
        match self.absent {}
    }

    /// `SwiftUI.Image.init(_:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:bundle:)"))]
    pub fn with_bundle(platform: Platform, name: &str, bundle: Option<&Bundle>) -> Image {
        let _ = (name, bundle);
        platform.never()
    }

    /// `SwiftUI.Image.init(_:bundle:label:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:bundle:label:)"))]
    pub fn with_bundle_label(
        platform: Platform,
        name: &str,
        bundle: Option<&Bundle>,
        label: &Text,
    ) -> Image {
        let _ = (name, bundle, label);
        platform.never()
    }

    /// `SwiftUI.Image.init(decorative:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(decorative:bundle:)"))]
    pub fn with_decorative_bundle(
        platform: Platform,
        name: &str,
        bundle: Option<&Bundle>,
    ) -> Image {
        let _ = (name, bundle);
        platform.never()
    }
}

impl Image {
    /// `SwiftUI.Image.init(systemName:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(systemName:)"))]
    pub fn with_system_name(platform: Platform, system_name: &str) -> Image {
        let _ = system_name;
        platform.never()
    }

    /// `SwiftUI.Image.init(systemName:variableValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(systemName:variableValue:)")
    )]
    pub fn with_system_name_variable_value(
        platform: Platform,
        system_name: &str,
        variable_value: Option<f64>,
    ) -> Image {
        let _ = (system_name, variable_value);
        platform.never()
    }

    /// `SwiftUI.Image.init(_:variableValue:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:variableValue:bundle:)"))]
    pub fn with_variable_value_bundle(
        platform: Platform,
        name: &str,
        variable_value: Option<f64>,
        bundle: Option<&Bundle>,
    ) -> Image {
        let _ = (name, variable_value, bundle);
        platform.never()
    }

    /// `SwiftUI.Image.init(_:variableValue:bundle:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(_:variableValue:bundle:label:)")
    )]
    pub fn with_variable_value_bundle_label(
        platform: Platform,
        name: &str,
        variable_value: Option<f64>,
        bundle: Option<&Bundle>,
        label: &Text,
    ) -> Image {
        let _ = (name, variable_value, bundle, label);
        platform.never()
    }

    /// `SwiftUI.Image.init(decorative:variableValue:bundle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(decorative:variableValue:bundle:)")
    )]
    pub fn with_decorative_variable_value_bundle(
        platform: Platform,
        name: &str,
        variable_value: Option<f64>,
        bundle: Option<&Bundle>,
    ) -> Image {
        let _ = (name, variable_value, bundle);
        platform.never()
    }

    /// `SwiftUI.Image.allowedDynamicRange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "allowedDynamicRange(_:)"))]
    pub fn allowed_dynamic_range(&self, range: Option<&ImageDynamicRange>) -> Image {
        let _ = range;
        match self.absent {}
    }
}
