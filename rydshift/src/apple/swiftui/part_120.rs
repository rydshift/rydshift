// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl SymbolEffectTransition {
    /// `SwiftUI.SymbolEffectTransition.body(content:phase:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "body(content:phase:)", main_actor)
    )]
    pub fn body(
        &self,
        main: MainThread,
        content: &PlaceholderContentView<SymbolEffectTransition>,
        phase: TransitionPhase,
    ) -> SomeView {
        let _ = (content, phase);
        main.never()
    }

    /// `SwiftUI.SymbolEffectTransition.properties`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "properties", main_actor)
    )]
    pub fn properties(main: MainThread) -> TransitionProperties {
        main.never()
    }
}

/// `SwiftUI.SymbolRenderingMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SymbolRenderingMode")
)]
pub struct SymbolRenderingMode {
    pub(crate) absent: Absent,
}

impl Clone for SymbolRenderingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SymbolRenderingMode {
    /// `SwiftUI.SymbolRenderingMode.monochrome`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "monochrome"))]
    pub fn monochrome(platform: Platform) -> SymbolRenderingMode {
        platform.never()
    }

    /// `SwiftUI.SymbolRenderingMode.multicolor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "multicolor"))]
    pub fn multicolor(platform: Platform) -> SymbolRenderingMode {
        platform.never()
    }

    /// `SwiftUI.SymbolRenderingMode.hierarchical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hierarchical"))]
    pub fn hierarchical(platform: Platform) -> SymbolRenderingMode {
        platform.never()
    }

    /// `SwiftUI.SymbolRenderingMode.palette`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "palette"))]
    pub fn palette(platform: Platform) -> SymbolRenderingMode {
        platform.never()
    }
}

/// `SwiftUI.SymbolVariants`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.SymbolVariants"))]
pub struct SymbolVariants {
    pub(crate) absent: Absent,
}

impl Clone for SymbolVariants {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SymbolVariants {
    /// `SwiftUI.SymbolVariants.none`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "none"))]
    pub fn none(platform: Platform) -> SymbolVariants {
        platform.never()
    }

    /// `SwiftUI.SymbolVariants.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, other: &SymbolVariants) -> bool {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.SymbolVariants.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.SystemFormatStyle.DateOffset`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SystemFormatStyle.DateOffset")
)]
pub struct SystemFormatStyleDateOffset {
    pub(crate) absent: Absent,
}

impl Clone for SystemFormatStyleDateOffset {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SystemFormatStyleDateOffset {
    /// `SwiftUI.SystemFormatStyle.DateOffset.calendar(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "calendar(_:)"))]
    pub fn calendar(&self, calendar: &Calendar) -> SystemFormatStyleDateOffset {
        let _ = calendar;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.DateOffset.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale(&self, locale: &Locale) -> SystemFormatStyleDateOffset {
        let _ = locale;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.DateOffset.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, reference_date: &Date) -> AttributedString {
        let _ = reference_date;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.DateOffset.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.DateOffset.discreteInput(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(before:)"))]
    pub fn discrete_input_before(&self, reference_date: &Date) -> Option<Date> {
        let _ = reference_date;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.DateOffset.discreteInput(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(after:)"))]
    pub fn discrete_input_after(&self, reference_date: &Date) -> Option<Date> {
        let _ = reference_date;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.DateOffset.input(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(before:)"))]
    pub fn input_before(&self, reference_date: &Date) -> Option<Date> {
        let _ = reference_date;
        match self.absent {}
    }

    /// `SwiftUI.SystemFormatStyle.DateOffset.input(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(after:)"))]
    pub fn input_after(&self, reference_date: &Date) -> Option<Date> {
        let _ = reference_date;
        match self.absent {}
    }
}

/// `SwiftUI.SystemFormatStyle.DateReference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SystemFormatStyle.DateReference")
)]
pub struct SystemFormatStyleDateReference {
    pub(crate) absent: Absent,
}

impl Clone for SystemFormatStyleDateReference {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
