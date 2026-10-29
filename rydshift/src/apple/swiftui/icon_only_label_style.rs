// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.IconOnlyLabelStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.IconOnlyLabelStyle")
)]
pub struct IconOnlyLabelStyle {
    pub(crate) absent: Absent,
}

impl Clone for IconOnlyLabelStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl IconOnlyLabelStyle {
    /// `SwiftUI.IconOnlyLabelStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> IconOnlyLabelStyle {
        platform.never()
    }
}

/// `SwiftUICore.IdentityTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.IdentityTransition")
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
    /// `SwiftUICore.IdentityTransition.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> IdentityTransition {
        platform.never()
    }

    /// `SwiftUICore.IdentityTransition.properties`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "properties", main_actor)
    )]
    pub fn properties(main: MainThread) -> TransitionProperties {
        main.never()
    }
}

/// `SwiftUICore.Image`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Image"))]
pub struct Image {
    pub(crate) absent: Absent,
}

impl Clone for Image {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Image {
    /// `SwiftUICore.Image.resizable(capInsets:resizingMode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "resizable(capInsets:resizingMode:)")
    )]
    pub fn resizable(&self, cap_insets: &EdgeInsets, resizing_mode: ImageResizingMode) -> Image {
        let _ = (cap_insets, resizing_mode);
        match self.absent {}
    }

    /// `SwiftUICore.Image.interpolation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "interpolation(_:)"))]
    pub fn interpolation(&self, interpolation: ImageInterpolation) -> Image {
        let _ = interpolation;
        match self.absent {}
    }

    /// `SwiftUICore.Image.antialiased(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "antialiased(_:)"))]
    pub fn antialiased(&self, is_antialiased: bool) -> Image {
        let _ = is_antialiased;
        match self.absent {}
    }

    /// `SwiftUICore.Image.symbolRenderingMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "symbolRenderingMode(_:)"))]
    pub fn symbol_rendering_mode(&self, mode: Option<&SymbolRenderingMode>) -> Image {
        let _ = mode;
        match self.absent {}
    }

    /// `SwiftUICore.Image.init(_:scale:orientation:label:)`.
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

    /// `SwiftUICore.Image.init(decorative:scale:orientation:)`.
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

    /// `SwiftUICore.Image.renderingMode(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "renderingMode(_:)"))]
    pub fn rendering_mode(&self, rendering_mode: Option<ImageTemplateRenderingMode>) -> Image {
        let _ = rendering_mode;
        match self.absent {}
    }

    /// `SwiftUICore.Image.init(_:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:bundle:)"))]
    pub fn with_bundle(platform: Platform, name: &str, bundle: Option<&Bundle>) -> Image {
        let _ = (name, bundle);
        platform.never()
    }

    /// `SwiftUICore.Image.init(_:bundle:label:)`.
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

    /// `SwiftUICore.Image.init(decorative:bundle:)`.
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
    /// `SwiftUICore.Image.init(systemName:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(systemName:)"))]
    pub fn with_system_name(platform: Platform, system_name: &str) -> Image {
        let _ = system_name;
        platform.never()
    }

    /// `SwiftUICore.Image.init(systemName:variableValue:)`.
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

    /// `SwiftUICore.Image.init(_:variableValue:bundle:)`.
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

    /// `SwiftUICore.Image.init(_:variableValue:bundle:label:)`.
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

    /// `SwiftUICore.Image.init(decorative:variableValue:bundle:)`.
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

    /// `SwiftUICore.Image.allowedDynamicRange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "allowedDynamicRange(_:)"))]
    pub fn allowed_dynamic_range(&self, range: Option<&ImageDynamicRange>) -> Image {
        let _ = range;
        match self.absent {}
    }
}
