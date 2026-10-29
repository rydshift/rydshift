// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl ContentShapeKinds {
    /// `SwiftUICore.ContentShapeKinds.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// Sets `SwiftUICore.ContentShapeKinds.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue", set))]
    pub fn set_raw_value(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.ContentShapeKinds.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> ContentShapeKinds {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.ContentShapeKinds.interaction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "interaction"))]
    pub fn interaction(platform: Platform) -> ContentShapeKinds {
        platform.never()
    }

    /// `SwiftUICore.ContentShapeKinds.dragPreview`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dragPreview"))]
    pub fn drag_preview(platform: Platform) -> ContentShapeKinds {
        platform.never()
    }

    /// `SwiftUICore.ContentShapeKinds.focusEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "focusEffect", available = "macOS 15.0")
    )]
    pub fn focus_effect(platform: Platform) -> ContentShapeKinds {
        platform.never()
    }

    /// `SwiftUICore.ContentShapeKinds.accessibility`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "accessibility"))]
    pub fn accessibility(platform: Platform) -> ContentShapeKinds {
        platform.never()
    }

    /// `SwiftUICore.ContentShapeKinds.contextMenuPreview`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "contextMenuPreview",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn context_menu_preview(platform: Platform) -> ContentShapeKinds {
        platform.never()
    }

    /// `SwiftUICore.ContentShapeKinds.hoverEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "hoverEffect",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn hover_effect(platform: Platform) -> ContentShapeKinds {
        platform.never()
    }
}

/// `SwiftUICore.ContentTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.ContentTransition")
)]
pub struct ContentTransition {
    pub(crate) absent: Absent,
}

impl Clone for ContentTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ContentTransition {
    /// `SwiftUICore.ContentTransition.symbolEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "symbolEffect", module = "SwiftUI")
    )]
    pub fn symbol_effect(platform: Platform) -> ContentTransition {
        platform.never()
    }

    /// `SwiftUICore.ContentTransition.identity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "identity"))]
    pub fn identity(platform: Platform) -> ContentTransition {
        platform.never()
    }

    /// `SwiftUICore.ContentTransition.opacity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "opacity"))]
    pub fn opacity(platform: Platform) -> ContentTransition {
        platform.never()
    }

    /// `SwiftUICore.ContentTransition.interpolate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "interpolate"))]
    pub fn interpolate(platform: Platform) -> ContentTransition {
        platform.never()
    }

    /// `SwiftUICore.ContentTransition.numericText(countsDown:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "numericText(countsDown:)")
    )]
    pub fn numeric_text_counts_down(platform: Platform, counts_down: bool) -> ContentTransition {
        let _ = counts_down;
        platform.never()
    }

    /// `SwiftUICore.ContentTransition.numericText(value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "numericText(value:)"))]
    pub fn numeric_text_value(platform: Platform, value: f64) -> ContentTransition {
        let _ = value;
        platform.never()
    }
}

/// `SwiftUI.ControlGroupStyleConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ControlGroupStyleConfiguration")
)]
pub struct ControlGroupStyleConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for ControlGroupStyleConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ControlGroupStyleConfiguration {
    /// `SwiftUI.ControlGroupStyleConfiguration.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "content"))]
    pub fn content(&self) -> ControlGroupStyleConfigurationContent {
        match self.absent {}
    }

    /// `SwiftUI.ControlGroupStyleConfiguration.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> ControlGroupStyleConfigurationLabel {
        match self.absent {}
    }
}

/// `SwiftUI.ControlGroupStyleConfiguration.Content`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ControlGroupStyleConfiguration.Content")
)]
pub struct ControlGroupStyleConfigurationContent {
    pub(crate) absent: Absent,
}

impl Clone for ControlGroupStyleConfigurationContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.ControlGroupStyleConfiguration.Label`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ControlGroupStyleConfiguration.Label")
)]
pub struct ControlGroupStyleConfigurationLabel {
    pub(crate) absent: Absent,
}

impl Clone for ControlGroupStyleConfigurationLabel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.ControlSize`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.ControlSize"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ControlSize {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "mini"))]
    Mini,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "small"))]
    Small,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "large"))]
    Large,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "extraLarge"))]
    ExtraLarge,
}
