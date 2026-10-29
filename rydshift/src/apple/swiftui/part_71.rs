// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl PageTabViewStyle {
    /// `SwiftUI.PageTabViewStyle.init(indexDisplayMode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(indexDisplayMode:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn with_index_display_mode(
        platform: Platform,
        index_display_mode: &PageTabViewStyleIndexDisplayMode,
    ) -> PageTabViewStyle {
        let _ = index_display_mode;
        platform.never()
    }
}

/// `SwiftUI.PageTabViewStyle.IndexDisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.PageTabViewStyle.IndexDisplayMode",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct PageTabViewStyleIndexDisplayMode {
    pub(crate) absent: Absent,
}

impl Clone for PageTabViewStyleIndexDisplayMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PageTabViewStyleIndexDisplayMode {
    /// `SwiftUI.PageTabViewStyle.IndexDisplayMode.automatic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "automatic",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn automatic(platform: Platform) -> PageTabViewStyleIndexDisplayMode {
        platform.never()
    }

    /// `SwiftUI.PageTabViewStyle.IndexDisplayMode.always`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "always", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn always(platform: Platform) -> PageTabViewStyleIndexDisplayMode {
        platform.never()
    }

    /// `SwiftUI.PageTabViewStyle.IndexDisplayMode.never`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "never", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn never_(platform: Platform) -> PageTabViewStyleIndexDisplayMode {
        platform.never()
    }
}

/// `SwiftUI.PagingScrollTargetBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PagingScrollTargetBehavior")
)]
pub struct PagingScrollTargetBehavior {
    pub(crate) absent: Absent,
}

impl Clone for PagingScrollTargetBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PagingScrollTargetBehavior {
    /// `SwiftUI.PagingScrollTargetBehavior.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PagingScrollTargetBehavior {
        platform.never()
    }
}

/// `SwiftUI.PaletteControlGroupStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PaletteControlGroupStyle")
)]
pub struct PaletteControlGroupStyle {
    pub(crate) absent: Absent,
}

impl Clone for PaletteControlGroupStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PaletteControlGroupStyle {
    /// `SwiftUI.PaletteControlGroupStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PaletteControlGroupStyle {
        platform.never()
    }
}

/// `SwiftUI.PalettePickerStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PalettePickerStyle")
)]
pub struct PalettePickerStyle {
    pub(crate) absent: Absent,
}

impl Clone for PalettePickerStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PalettePickerStyle {
    /// `SwiftUI.PalettePickerStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PalettePickerStyle {
        platform.never()
    }
}

/// `SwiftUI.PaletteSelectionEffect`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.PaletteSelectionEffect")
)]
pub struct PaletteSelectionEffect {
    pub(crate) absent: Absent,
}

impl Clone for PaletteSelectionEffect {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PaletteSelectionEffect {
    /// `SwiftUI.PaletteSelectionEffect.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> PaletteSelectionEffect {
        platform.never()
    }

    /// `SwiftUI.PaletteSelectionEffect.symbolVariant(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "symbolVariant(_:)"))]
    pub fn symbol_variant(platform: Platform, variant: &SymbolVariants) -> PaletteSelectionEffect {
        let _ = variant;
        platform.never()
    }

    /// `SwiftUI.PaletteSelectionEffect.custom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "custom"))]
    pub fn custom(platform: Platform) -> PaletteSelectionEffect {
        platform.never()
    }
}

/// `SwiftUI.PasteButton`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.PasteButton"))]
pub struct PasteButton {
    pub(crate) absent: Absent,
}

impl Clone for PasteButton {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.Path`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Path"))]
pub struct Path {
    pub(crate) absent: Absent,
}

impl Clone for Path {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
