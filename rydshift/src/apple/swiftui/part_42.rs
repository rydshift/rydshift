// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl EnvironmentValues {
    /// `SwiftUI.EnvironmentValues.openURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "openURL", main_actor))]
    pub fn open_url(&self, main: MainThread) -> OpenUrlAction {
        main.never()
    }

    /// Sets `SwiftUI.EnvironmentValues.openURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "openURL", set, main_actor))]
    pub fn set_open_url(&mut self, main: MainThread, value: &OpenUrlAction) {
        let _ = value;
        main.never()
    }

    /// `SwiftUI.EnvironmentValues.fontResolutionContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fontResolutionContext"))]
    pub fn font_resolution_context(&self) -> FontContext {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.isLuminanceReduced`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLuminanceReduced"))]
    pub fn is_luminance_reduced(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.isLuminanceReduced`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLuminanceReduced", set))]
    pub fn set_is_luminance_reduced(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.redactionReasons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "redactionReasons"))]
    pub fn redaction_reasons(&self) -> RedactionReasons {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.redactionReasons`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "redactionReasons", set))]
    pub fn set_redaction_reasons(&mut self, value: &RedactionReasons) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.controlSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "controlSize"))]
    pub fn control_size(&self) -> ControlSize {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.controlSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "controlSize", set))]
    pub fn set_control_size(&mut self, value: ControlSize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.backgroundMaterial`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundMaterial"))]
    pub fn background_material(&self) -> Option<Material> {
        match self.absent {}
    }
}

impl EnvironmentValues {
    /// Sets `SwiftUI.EnvironmentValues.backgroundMaterial`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundMaterial", set))]
    pub fn set_background_material(&mut self, value: Option<&Material>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.materialActiveAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "materialActiveAppearance"))]
    pub fn material_active_appearance(&self) -> MaterialActiveAppearance {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.materialActiveAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "materialActiveAppearance", set)
    )]
    pub fn set_material_active_appearance(&mut self, value: &MaterialActiveAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.symbolRenderingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolRenderingMode"))]
    pub fn symbol_rendering_mode(&self) -> Option<SymbolRenderingMode> {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.symbolRenderingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "symbolRenderingMode", set))]
    pub fn set_symbol_rendering_mode(&mut self, value: Option<&SymbolRenderingMode>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.multilineTextAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "multilineTextAlignment"))]
    pub fn multiline_text_alignment(&self) -> TextAlignment {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.multilineTextAlignment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "multilineTextAlignment", set)
    )]
    pub fn set_multiline_text_alignment(&mut self, value: TextAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.truncationMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "truncationMode"))]
    pub fn truncation_mode(&self) -> TextTruncationMode {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.truncationMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "truncationMode", set))]
    pub fn set_truncation_mode(&mut self, value: TextTruncationMode) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.lineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineSpacing"))]
    pub fn line_spacing(&self) -> f64 {
        match self.absent {}
    }
}

impl EnvironmentValues {
    /// Sets `SwiftUI.EnvironmentValues.lineSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineSpacing", set))]
    pub fn set_line_spacing(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.allowsTightening`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsTightening"))]
    pub fn allows_tightening(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.allowsTightening`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsTightening", set))]
    pub fn set_allows_tightening(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor"))]
    pub fn minimum_scale_factor(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.minimumScaleFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumScaleFactor", set))]
    pub fn set_minimum_scale_factor(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.textCase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textCase"))]
    pub fn text_case(&self) -> Option<TextCase> {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.textCase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textCase", set))]
    pub fn set_text_case(&mut self, value: Option<TextCase>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.lineLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineLimit"))]
    pub fn line_limit(&self) -> Option<isize> {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.lineLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineLimit", set))]
    pub fn set_line_limit(&mut self, value: Option<isize>) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.backgroundProminence`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundProminence"))]
    pub fn background_prominence(&self) -> BackgroundProminence {
        match self.absent {}
    }
}
