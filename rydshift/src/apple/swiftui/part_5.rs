// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Alignment {
    /// `SwiftUICore.Alignment.horizontal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontal"))]
    pub fn horizontal(&self) -> HorizontalAlignment {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Alignment.horizontal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "horizontal", set))]
    pub fn set_horizontal(&mut self, value: &HorizontalAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Alignment.vertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "vertical"))]
    pub fn vertical(&self) -> VerticalAlignment {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Alignment.vertical`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "vertical", set))]
    pub fn set_vertical(&mut self, value: &VerticalAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Alignment.init(horizontal:vertical:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(horizontal:vertical:)"))]
    pub fn with_horizontal_vertical(
        platform: Platform,
        horizontal: &HorizontalAlignment,
        vertical: &VerticalAlignment,
    ) -> Alignment {
        let _ = (horizontal, vertical);
        platform.never()
    }

    /// `SwiftUICore.Alignment.center`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "center"))]
    pub fn center(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUICore.Alignment.leading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "leading"))]
    pub fn leading(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUICore.Alignment.trailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "trailing"))]
    pub fn trailing(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUICore.Alignment.top`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "top"))]
    pub fn top(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUICore.Alignment.bottom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottom"))]
    pub fn bottom(platform: Platform) -> Alignment {
        platform.never()
    }
}

impl Alignment {
    /// `SwiftUICore.Alignment.topLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "topLeading"))]
    pub fn top_leading(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUICore.Alignment.topTrailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "topTrailing"))]
    pub fn top_trailing(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUICore.Alignment.bottomLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottomLeading"))]
    pub fn bottom_leading(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUICore.Alignment.bottomTrailing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bottomTrailing"))]
    pub fn bottom_trailing(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUICore.Alignment.centerFirstTextBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "centerFirstTextBaseline")
    )]
    pub fn center_first_text_baseline(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUICore.Alignment.centerLastTextBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "centerLastTextBaseline")
    )]
    pub fn center_last_text_baseline(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUICore.Alignment.leadingFirstTextBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "leadingFirstTextBaseline")
    )]
    pub fn leading_first_text_baseline(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUICore.Alignment.leadingLastTextBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "leadingLastTextBaseline")
    )]
    pub fn leading_last_text_baseline(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUICore.Alignment.trailingFirstTextBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "trailingFirstTextBaseline")
    )]
    pub fn trailing_first_text_baseline(platform: Platform) -> Alignment {
        platform.never()
    }

    /// `SwiftUICore.Alignment.trailingLastTextBaseline`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "trailingLastTextBaseline")
    )]
    pub fn trailing_last_text_baseline(platform: Platform) -> Alignment {
        platform.never()
    }
}

/// `SwiftUI.AlternatingRowBackgroundBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.AlternatingRowBackgroundBehavior",
        available = "macOS 15.0"
    )
)]
pub struct AlternatingRowBackgroundBehavior {
    pub(crate) absent: Absent,
}

impl Clone for AlternatingRowBackgroundBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AlternatingRowBackgroundBehavior {
    /// `SwiftUI.AlternatingRowBackgroundBehavior.automatic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "automatic", available = "macOS 15.0")
    )]
    pub fn automatic(platform: Platform) -> AlternatingRowBackgroundBehavior {
        platform.never()
    }

    /// `SwiftUI.AlternatingRowBackgroundBehavior.enabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "enabled", available = "macOS 15.0")
    )]
    pub fn enabled(platform: Platform) -> AlternatingRowBackgroundBehavior {
        platform.never()
    }

    /// `SwiftUI.AlternatingRowBackgroundBehavior.disabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disabled", available = "macOS 15.0")
    )]
    pub fn disabled(platform: Platform) -> AlternatingRowBackgroundBehavior {
        platform.never()
    }

    /// `SwiftUI.AlternatingRowBackgroundBehavior.hashValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hashValue", available = "macOS 15.0")
    )]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.Angle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Angle"))]
pub struct Angle {
    pub(crate) absent: Absent,
}

impl Clone for Angle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
