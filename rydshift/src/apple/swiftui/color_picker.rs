// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.ColorPicker`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ColorPicker"))]
pub struct ColorPicker<Label: View> {
    pub(crate) absent: Absent,
    label: PhantomData<Label>,
}

impl<Label: View> Clone for ColorPicker<Label> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.label;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ColorPicker` to `SwiftUI.View`.
impl<Label: View> View for ColorPicker<Label> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.label);
        main.never::<SomeView>()
    }
}

impl<Label: View> ColorPicker<Label> {
    /// `SwiftUI.ColorPicker.init(selection:supportsOpacity:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(selection:supportsOpacity:label:)", builder = "label")
    )]
    pub fn with_selection_supports_opacity_label_binding_color(
        platform: Platform,
        selection: &Binding<Color>,
        supports_opacity: bool,
        label: Label,
    ) -> ColorPicker<Label> {
        let _ = (selection, supports_opacity, label);
        platform.never()
    }

    /// `SwiftUI.ColorPicker.init(selection:supportsOpacity:label:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(selection:supportsOpacity:label:)", builder = "label")
    )]
    pub fn with_selection_supports_opacity_label_binding_cg_color(
        platform: Platform,
        selection: &Binding<CgColor>,
        supports_opacity: bool,
        label: Label,
    ) -> ColorPicker<Label> {
        let _ = (selection, supports_opacity, label);
        platform.never()
    }
}

/// `SwiftUI.ColorRenderingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.ColorRenderingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ColorRenderingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "nonLinear"))]
    NonLinear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "linear"))]
    Linear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "extendedLinear"))]
    ExtendedLinear,
}

/// `SwiftUI.Color.Resolved`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Color.Resolved"))]
pub struct ColorResolved {
    pub(crate) absent: Absent,
}

impl Clone for ColorResolved {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ColorResolved {
    /// `SwiftUI.Color.Resolved.linearRed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "linearRed"))]
    pub fn linear_red(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Color.Resolved.linearRed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "linearRed", set))]
    pub fn set_linear_red(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Color.Resolved.linearGreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "linearGreen"))]
    pub fn linear_green(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Color.Resolved.linearGreen`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "linearGreen", set))]
    pub fn set_linear_green(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Color.Resolved.linearBlue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "linearBlue"))]
    pub fn linear_blue(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Color.Resolved.linearBlue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "linearBlue", set))]
    pub fn set_linear_blue(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Color.Resolved.opacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opacity"))]
    pub fn opacity(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Color.Resolved.opacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opacity", set))]
    pub fn set_opacity(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Color.Resolved.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.Color.Resolved.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> String {
        match self.absent {}
    }
}

impl ColorResolved {
    /// `SwiftUI.Color.Resolved.init(colorSpace:red:green:blue:opacity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(colorSpace:red:green:blue:opacity:)")
    )]
    pub fn with_color_space_red_green_blue_opacity(
        platform: Platform,
        color_space: ColorRgbColorSpace,
        red: f32,
        green: f32,
        blue: f32,
        opacity: f32,
    ) -> ColorResolved {
        let _ = (color_space, red, green, blue, opacity);
        platform.never()
    }

    /// `SwiftUI.Color.Resolved.red`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "red"))]
    pub fn red(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Color.Resolved.red`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "red", set))]
    pub fn set_red(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Color.Resolved.green`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "green"))]
    pub fn green(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Color.Resolved.green`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "green", set))]
    pub fn set_green(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Color.Resolved.blue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "blue"))]
    pub fn blue(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Color.Resolved.blue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "blue", set))]
    pub fn set_blue(&mut self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Color.Resolved.cgColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgColor"))]
    pub fn cg_color(&self) -> CgColor {
        match self.absent {}
    }
}
