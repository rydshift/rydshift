// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl FontWeight {
    /// `SwiftUI.Font.Weight.ultraLight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ultraLight"))]
    pub fn ultra_light(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUI.Font.Weight.thin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "thin"))]
    pub fn thin(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUI.Font.Weight.light`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "light"))]
    pub fn light(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUI.Font.Weight.regular`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "regular"))]
    pub fn regular(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUI.Font.Weight.medium`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "medium"))]
    pub fn medium(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUI.Font.Weight.semibold`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "semibold"))]
    pub fn semibold(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUI.Font.Weight.bold`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bold"))]
    pub fn bold(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUI.Font.Weight.heavy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "heavy"))]
    pub fn heavy(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUI.Font.Weight.black`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "black"))]
    pub fn black(platform: Platform) -> FontWeight {
        platform.never()
    }

    /// `SwiftUI.Font.Weight.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.Font.Width`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.Font.Width"))]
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
    /// `SwiftUI.Font.Width.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value"))]
    pub fn value(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `SwiftUI.Font.Width.value`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "value", set))]
    pub fn set_value(&mut self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.Font.Width.compressed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "compressed"))]
    pub fn compressed(platform: Platform) -> FontWidth {
        platform.never()
    }

    /// `SwiftUI.Font.Width.condensed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "condensed"))]
    pub fn condensed(platform: Platform) -> FontWidth {
        platform.never()
    }

    /// `SwiftUI.Font.Width.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> FontWidth {
        platform.never()
    }

    /// `SwiftUI.Font.Width.expanded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "expanded"))]
    pub fn expanded(platform: Platform) -> FontWidth {
        platform.never()
    }

    /// `SwiftUI.Font.Width.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, value: f64) -> FontWidth {
        let _ = value;
        platform.never()
    }

    /// `SwiftUI.Font.Width.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUI.ForEachSectionCollection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ForEachSectionCollection")
)]
pub struct ForEachSectionCollection<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for ForEachSectionCollection<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

impl<Content: View> ForEachSectionCollection<Content> {
    /// `SwiftUI.ForEachSectionCollection.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.ForEachSectionCollection.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.ForEachSectionCollection.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> SectionConfiguration {
        let _ = index;
        match self.absent {}
    }
}

/// `SwiftUI.ForEachSubviewCollection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.ForEachSubviewCollection")
)]
pub struct ForEachSubviewCollection<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for ForEachSubviewCollection<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

impl<Content: View> ForEachSubviewCollection<Content> {
    /// `SwiftUI.ForEachSubviewCollection.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.ForEachSubviewCollection.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUI.ForEachSubviewCollection.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> Subview {
        let _ = index;
        match self.absent {}
    }
}

/// `SwiftUI.ForegroundStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ForegroundStyle"))]
pub struct ForegroundStyle {
    pub(crate) absent: Absent,
}

impl Clone for ForegroundStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
