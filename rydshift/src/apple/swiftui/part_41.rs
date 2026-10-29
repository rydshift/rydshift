// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Font {
    /// `SwiftUICore.Font.uppercaseSmallCaps(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "uppercaseSmallCaps(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn uppercase_small_caps_bool(&self, since: Since26_0, is_active: bool) -> Font {
        let _ = (since, is_active);
        match self.absent {}
    }

    /// `SwiftUICore.Font.monospacedDigit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "monospacedDigit()"))]
    pub fn monospaced_digit(&self) -> Font {
        match self.absent {}
    }

    /// `SwiftUICore.Font.weight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "weight(_:)"))]
    pub fn weight(&self, weight: &FontWeight) -> Font {
        let _ = weight;
        match self.absent {}
    }

    /// `SwiftUICore.Font.width(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "width(_:)"))]
    pub fn width(&self, width: &FontWidth) -> Font {
        let _ = width;
        match self.absent {}
    }

    /// `SwiftUICore.Font.bold()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bold()"))]
    pub fn bold(&self) -> Font {
        match self.absent {}
    }

    /// `SwiftUICore.Font.bold(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "bold(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn bold_bool(&self, since: Since26_0, is_active: bool) -> Font {
        let _ = (since, is_active);
        match self.absent {}
    }

    /// `SwiftUICore.Font.monospaced()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "monospaced()"))]
    pub fn monospaced(&self) -> Font {
        match self.absent {}
    }

    /// `SwiftUICore.Font.monospaced(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "monospaced(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn monospaced_bool(&self, since: Since26_0, is_active: bool) -> Font {
        let _ = (since, is_active);
        match self.absent {}
    }

    /// `SwiftUICore.Font.leading(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "leading(_:)"))]
    pub fn leading(&self, leading: FontLeading) -> Font {
        let _ = leading;
        match self.absent {}
    }

    /// `SwiftUICore.Font.pointSize(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "pointSize(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn point_size(&self, since: Since26_0, size: f64) -> Font {
        let _ = (since, size);
        match self.absent {}
    }
}

impl Font {
    /// `SwiftUICore.Font.scaled(by:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "scaled(by:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn scaled(&self, since: Since26_0, factor: f64) -> Font {
        let _ = (since, factor);
        match self.absent {}
    }

    /// `SwiftUICore.Font.default`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "default",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn default(platform: Platform, since: Since26_0) -> Font {
        let _ = since;
        platform.never()
    }

    /// `SwiftUICore.Font.custom(_:size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "custom(_:size:)"))]
    pub fn custom_size(platform: Platform, name: &str, size: f64) -> Font {
        let _ = (name, size);
        platform.never()
    }

    /// `SwiftUICore.Font.custom(_:size:relativeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "custom(_:size:relativeTo:)")
    )]
    pub fn custom_size_relative_to(
        platform: Platform,
        name: &str,
        size: f64,
        text_style: FontTextStyle,
    ) -> Font {
        let _ = (name, size, text_style);
        platform.never()
    }

    /// `SwiftUICore.Font.custom(_:fixedSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "custom(_:fixedSize:)"))]
    pub fn custom_fixed_size(platform: Platform, name: &str, fixed_size: f64) -> Font {
        let _ = (name, fixed_size);
        platform.never()
    }

    /// `SwiftUICore.Font.system(size:weight:design:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "system(size:weight:design:)")
    )]
    pub fn system_size_weight_design(
        platform: Platform,
        size: f64,
        weight: Option<&FontWeight>,
        design: Option<FontDesign>,
    ) -> Font {
        let _ = (size, weight, design);
        platform.never()
    }
}

/// `SwiftUICore.Font.Context`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Font.Context"))]
pub struct FontContext {
    pub(crate) absent: Absent,
}

impl Clone for FontContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FontContext {
    /// `SwiftUICore.Font.Context.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Font.Context.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `SwiftUICore.Font.Design`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.Font.Design"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FontDesign {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "serif"))]
    Serif,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rounded"))]
    Rounded,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "monospaced"))]
    Monospaced,
}

/// `SwiftUICore.Font.Leading`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.Font.Leading"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FontLeading {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tight"))]
    Tight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "loose"))]
    Loose,
}
