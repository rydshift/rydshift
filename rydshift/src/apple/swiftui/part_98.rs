// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl SubviewsCollectionSlice {
    /// `SwiftUICore.SubviewsCollectionSlice.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> Subview {
        let _ = index;
        match self.absent {}
    }

    /// `SwiftUICore.SubviewsCollectionSlice.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.SubviewsCollectionSlice.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.SwitchToggleStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SwitchToggleStyle")
)]
pub struct SwitchToggleStyle {
    pub(crate) absent: Absent,
}

impl Clone for SwitchToggleStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SwitchToggleStyle {
    /// `SwiftUI.SwitchToggleStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> SwitchToggleStyle {
        platform.never()
    }
}

/// `SwiftUI.SymbolEffectTransition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SymbolEffectTransition")
)]
pub struct SymbolEffectTransition {
    pub(crate) absent: Absent,
}

impl Clone for SymbolEffectTransition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SymbolEffectTransition {
    /// `SwiftUI.SymbolEffectTransition.properties`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "properties", main_actor)
    )]
    pub fn properties(main: MainThread) -> TransitionProperties {
        main.never()
    }
}

/// `SwiftUICore.SymbolRenderingMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.SymbolRenderingMode")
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
    /// `SwiftUICore.SymbolRenderingMode.monochrome`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "monochrome"))]
    pub fn monochrome(platform: Platform) -> SymbolRenderingMode {
        platform.never()
    }

    /// `SwiftUICore.SymbolRenderingMode.multicolor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "multicolor"))]
    pub fn multicolor(platform: Platform) -> SymbolRenderingMode {
        platform.never()
    }

    /// `SwiftUICore.SymbolRenderingMode.hierarchical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hierarchical"))]
    pub fn hierarchical(platform: Platform) -> SymbolRenderingMode {
        platform.never()
    }

    /// `SwiftUICore.SymbolRenderingMode.palette`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "palette"))]
    pub fn palette(platform: Platform) -> SymbolRenderingMode {
        platform.never()
    }
}

/// `SwiftUICore.SymbolVariants`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.SymbolVariants")
)]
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
    /// `SwiftUICore.SymbolVariants.none`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "none"))]
    pub fn none(platform: Platform) -> SymbolVariants {
        platform.never()
    }

    /// `SwiftUICore.SymbolVariants.contains(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "contains(_:)"))]
    pub fn contains(&self, other: &SymbolVariants) -> bool {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUICore.SymbolVariants.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.SystemFormatStyle.DateOffset`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.SystemFormatStyle.DateOffset")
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
    /// `SwiftUICore.SystemFormatStyle.DateOffset.calendar(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "calendar(_:)"))]
    pub fn calendar(&self, calendar: &Calendar) -> SystemFormatStyleDateOffset {
        let _ = calendar;
        match self.absent {}
    }

    /// `SwiftUICore.SystemFormatStyle.DateOffset.locale(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locale(_:)"))]
    pub fn locale(&self, locale: &Locale) -> SystemFormatStyleDateOffset {
        let _ = locale;
        match self.absent {}
    }

    /// `SwiftUICore.SystemFormatStyle.DateOffset.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, reference_date: &Date) -> AttributedString {
        let _ = reference_date;
        match self.absent {}
    }

    /// `SwiftUICore.SystemFormatStyle.DateOffset.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.SystemFormatStyle.DateOffset.discreteInput(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(before:)"))]
    pub fn discrete_input_before(&self, reference_date: &Date) -> Option<Date> {
        let _ = reference_date;
        match self.absent {}
    }

    /// `SwiftUICore.SystemFormatStyle.DateOffset.discreteInput(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discreteInput(after:)"))]
    pub fn discrete_input_after(&self, reference_date: &Date) -> Option<Date> {
        let _ = reference_date;
        match self.absent {}
    }

    /// `SwiftUICore.SystemFormatStyle.DateOffset.input(before:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(before:)"))]
    pub fn input_before(&self, reference_date: &Date) -> Option<Date> {
        let _ = reference_date;
        match self.absent {}
    }

    /// `SwiftUICore.SystemFormatStyle.DateOffset.input(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "input(after:)"))]
    pub fn input_after(&self, reference_date: &Date) -> Option<Date> {
        let _ = reference_date;
        match self.absent {}
    }
}
