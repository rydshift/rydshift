// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Font {
    /// `SwiftUI.Font.scaled(by:)`.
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

    /// `SwiftUI.Font.default`.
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

    /// `SwiftUI.Font.custom(_:size:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "custom(_:size:)"))]
    pub fn custom_size(platform: Platform, name: &str, size: f64) -> Font {
        let _ = (name, size);
        platform.never()
    }

    /// `SwiftUI.Font.custom(_:size:relativeTo:)`.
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

    /// `SwiftUI.Font.custom(_:fixedSize:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "custom(_:fixedSize:)"))]
    pub fn custom_fixed_size(platform: Platform, name: &str, fixed_size: f64) -> Font {
        let _ = (name, fixed_size);
        platform.never()
    }

    /// `SwiftUI.Font.system(size:weight:design:)`.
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

/// `SwiftUI.Font.Context`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Font.Context"))]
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
    /// `SwiftUI.Font.Context.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.Font.Context.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }
}

/// `SwiftUI.Font.Design`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.Font.Design"))]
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

/// `SwiftUI.Font.Leading`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.Font.Leading"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FontLeading {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "tight"))]
    Tight,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "loose"))]
    Loose,
}

/// `SwiftUI.Font.TextStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUI.Font.TextStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum FontTextStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "largeTitle"))]
    LargeTitle,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "title"))]
    Title,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "title2"))]
    Title2,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "title3"))]
    Title3,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "headline"))]
    Headline,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "subheadline"))]
    Subheadline,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "body"))]
    Body,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "callout"))]
    Callout,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "footnote"))]
    Footnote,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "caption"))]
    Caption,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "caption2"))]
    Caption2,
}

/// `SwiftUI.Font.Weight`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Font.Weight"))]
pub struct FontWeight {
    pub(crate) absent: Absent,
}

impl Clone for FontWeight {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
