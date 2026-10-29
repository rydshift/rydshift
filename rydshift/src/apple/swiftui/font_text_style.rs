// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUICore.Font.TextStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "SwiftUICore.Font.TextStyle"))]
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

/// `SwiftUICore.Font.Weight`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Font.Weight"))]
pub struct FontWeight {
    pub(crate) absent: Absent,
}

impl Clone for FontWeight {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FontWeight {
    /// `SwiftUICore.Font.Weight.ultraLight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ultraLight"))]
    pub fn ultra_light(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUICore.Font.Weight.thin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "thin"))]
    pub fn thin(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUICore.Font.Weight.light`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "light"))]
    pub fn light(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUICore.Font.Weight.regular`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "regular"))]
    pub fn regular(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUICore.Font.Weight.medium`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "medium"))]
    pub fn medium(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUICore.Font.Weight.semibold`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "semibold"))]
    pub fn semibold(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUICore.Font.Weight.bold`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bold"))]
    pub fn bold(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUICore.Font.Weight.heavy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "heavy"))]
    pub fn heavy(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUICore.Font.Weight.black`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "black"))]
    pub fn black(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUICore.Font.Weight.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.Font.Width`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Font.Width"))]
pub struct FontWidth {
    pub(crate) absent: Absent,
}

impl Clone for FontWidth {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl FontWidth {
    /// `SwiftUICore.Font.Width.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value"))]
    pub fn value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Font.Width.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value", set))]
    pub fn set_value(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Font.Width.compressed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "compressed"))]
    pub fn compressed(platform: Platform) -> FontWidth {
        platform.never()
    }

    /// `SwiftUICore.Font.Width.condensed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "condensed"))]
    pub fn condensed(platform: Platform) -> FontWidth {
        platform.never()
    }

    /// `SwiftUICore.Font.Width.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> FontWidth {
        platform.never()
    }

    /// `SwiftUICore.Font.Width.expanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "expanded"))]
    pub fn expanded(platform: Platform) -> FontWidth {
        platform.never()
    }

    /// `SwiftUICore.Font.Width.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, value: f64) -> FontWidth {
        let _ = value;
        platform.never()
    }

    /// `SwiftUICore.Font.Width.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.ForegroundStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.ForegroundStyle")
)]
pub struct ForegroundStyle {
    pub(crate) absent: Absent,
}

impl Clone for ForegroundStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl ForegroundStyle {
    /// `SwiftUICore.ForegroundStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> ForegroundStyle {
        platform.never()
    }
}

/// `SwiftUI.FormPresentationSizing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.FormPresentationSizing")
)]
pub struct FormPresentationSizing {
    pub(crate) absent: Absent,
}

impl Clone for FormPresentationSizing {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
