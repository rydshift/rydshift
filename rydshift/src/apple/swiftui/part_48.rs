// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Font {
    /// `SwiftUI.Font.caption`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "caption"))]
    pub fn caption(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUI.Font.caption2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "caption2"))]
    pub fn caption2(platform: Platform) -> Font {
        platform.never()
    }

    /// `SwiftUI.Font.system(_:design:weight:)`.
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

    /// `SwiftUI.Font.italic()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "italic()"))]
    pub fn italic(&self) -> Font {
        match self.absent {}
    }

    /// `SwiftUI.Font.italic(_:)`.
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

    /// `SwiftUI.Font.smallCaps()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "smallCaps()"))]
    pub fn small_caps(&self) -> Font {
        match self.absent {}
    }

    /// `SwiftUI.Font.smallCaps(_:)`.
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

    /// `SwiftUI.Font.lowercaseSmallCaps()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lowercaseSmallCaps()"))]
    pub fn lowercase_small_caps(&self) -> Font {
        match self.absent {}
    }

    /// `SwiftUI.Font.lowercaseSmallCaps(_:)`.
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

    /// `SwiftUI.Font.uppercaseSmallCaps()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "uppercaseSmallCaps()"))]
    pub fn uppercase_small_caps(&self) -> Font {
        match self.absent {}
    }
}

impl Font {
    /// `SwiftUI.Font.uppercaseSmallCaps(_:)`.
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

    /// `SwiftUI.Font.monospacedDigit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "monospacedDigit()"))]
    pub fn monospaced_digit(&self) -> Font {
        match self.absent {}
    }

    /// `SwiftUI.Font.weight(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "weight(_:)"))]
    pub fn weight(&self, weight: &FontWeight) -> Font {
        let _ = weight;
        match self.absent {}
    }

    /// `SwiftUI.Font.width(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "width(_:)"))]
    pub fn width(&self, width: &FontWidth) -> Font {
        let _ = width;
        match self.absent {}
    }

    /// `SwiftUI.Font.bold()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "bold()"))]
    pub fn bold(&self) -> Font {
        match self.absent {}
    }

    /// `SwiftUI.Font.bold(_:)`.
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

    /// `SwiftUI.Font.monospaced()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "monospaced()"))]
    pub fn monospaced(&self) -> Font {
        match self.absent {}
    }

    /// `SwiftUI.Font.monospaced(_:)`.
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

    /// `SwiftUI.Font.leading(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "leading(_:)"))]
    pub fn leading(&self, leading: FontLeading) -> Font {
        let _ = leading;
        match self.absent {}
    }

    /// `SwiftUI.Font.pointSize(_:)`.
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
