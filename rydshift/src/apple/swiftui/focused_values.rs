// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.FocusedValues`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.FocusedValues"))]
pub struct FocusedValues {
    pub(crate) absent: Absent,
}

impl Clone for FocusedValues {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUICore.Font`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Font"))]
pub struct Font {
    pub(crate) absent: Absent,
}

impl Clone for Font {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Font {
    /// `SwiftUICore.Font.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Font.largeTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "largeTitle"))]
    pub fn large_title(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUICore.Font.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title"))]
    pub fn title(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUICore.Font.title2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title2"))]
    pub fn title2(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUICore.Font.title3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title3"))]
    pub fn title3(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUICore.Font.headline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "headline"))]
    pub fn headline(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUICore.Font.subheadline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "subheadline"))]
    pub fn subheadline(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUICore.Font.body`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "body"))]
    pub fn body(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUICore.Font.callout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "callout"))]
    pub fn callout(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUICore.Font.footnote`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "footnote"))]
    pub fn footnote(platform: Platform) -> Font {
        platform.never()
    }
}

impl Font {
    /// `SwiftUICore.Font.caption`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "caption"))]
    pub fn caption(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUICore.Font.caption2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "caption2"))]
    pub fn caption2(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUICore.Font.system(_:design:weight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "system(_:design:weight:)")
    )]
    pub fn system_design_weight(
        platform: Platform,
        style: FontTextStyle,
        design: Option<FontDesign>,
        weight: Option<&FontWeight>,
    ) -> Font {
        let _ = (style, design, weight);
        platform.never()
    }

    /// `SwiftUICore.Font.italic()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "italic()"))]
    pub fn italic(&self) -> Font {
        match self.absent {}
    }

    /// `SwiftUICore.Font.italic(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "italic(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn italic_bool(&self, since: Since26_0, is_active: bool) -> Font {
        let _ = (since, is_active);
        match self.absent {}
    }

    /// `SwiftUICore.Font.smallCaps()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "smallCaps()"))]
    pub fn small_caps(&self) -> Font {
        match self.absent {}
    }

    /// `SwiftUICore.Font.smallCaps(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "smallCaps(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn small_caps_bool(&self, since: Since26_0, is_active: bool) -> Font {
        let _ = (since, is_active);
        match self.absent {}
    }

    /// `SwiftUICore.Font.lowercaseSmallCaps()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lowercaseSmallCaps()"))]
    pub fn lowercase_small_caps(&self) -> Font {
        match self.absent {}
    }

    /// `SwiftUICore.Font.lowercaseSmallCaps(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "lowercaseSmallCaps(_:)",
            available = "macOS 26.0, iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn lowercase_small_caps_bool(&self, since: Since26_0, is_active: bool) -> Font {
        let _ = (since, is_active);
        match self.absent {}
    }

    /// `SwiftUICore.Font.uppercaseSmallCaps()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "uppercaseSmallCaps()"))]
    pub fn uppercase_small_caps(&self) -> Font {
        match self.absent {}
    }
}
