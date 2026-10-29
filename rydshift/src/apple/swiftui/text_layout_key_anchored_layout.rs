// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUICore.Text.LayoutKey.AnchoredLayout`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Text.LayoutKey.AnchoredLayout")
)]
pub struct TextLayoutKeyAnchoredLayout {
    pub(crate) absent: Absent,
}

impl Clone for TextLayoutKeyAnchoredLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextLayoutKeyAnchoredLayout {
    /// `SwiftUICore.Text.LayoutKey.AnchoredLayout.layout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layout"))]
    pub fn layout(&self) -> TextLayout {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Text.LayoutKey.AnchoredLayout.layout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layout", set))]
    pub fn set_layout(&mut self, value: &TextLayout) {
        let _ = value;
        match self.absent {}
    }
}

/// `SwiftUICore.Text.Layout.Line`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Text.Layout.Line")
)]
pub struct TextLayoutLine {
    pub(crate) absent: Absent,
}

impl Clone for TextLayoutLine {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextLayoutLine {
    /// `SwiftUICore.Text.Layout.Line.origin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "origin"))]
    pub fn origin(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Text.Layout.Line.origin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "origin", set))]
    pub fn set_origin(&mut self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.Line.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.Line.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.Line.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> TextLayoutRun {
        let _ = index;
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.Line.typographicBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typographicBounds"))]
    pub fn typographic_bounds(&self) -> TextLayoutTypographicBounds {
        match self.absent {}
    }
}

/// `SwiftUICore.Text.Layout.Run`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Text.Layout.Run")
)]
pub struct TextLayoutRun {
    pub(crate) absent: Absent,
}

impl Clone for TextLayoutRun {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextLayoutRun {
    /// `SwiftUICore.Text.Layout.Run.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.Run.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.Run.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> TextLayoutRunSlice {
        let _ = index;
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.Run.layoutDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutDirection"))]
    pub fn layout_direction(&self) -> LayoutDirection {
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.Run.typographicBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typographicBounds"))]
    pub fn typographic_bounds(&self) -> TextLayoutTypographicBounds {
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.Run.characterIndices`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characterIndices"))]
    pub fn character_indices(&self) -> Vec<TextLayoutCharacterIndex> {
        match self.absent {}
    }
}

/// `SwiftUICore.Text.Layout.RunSlice`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Text.Layout.RunSlice")
)]
pub struct TextLayoutRunSlice {
    pub(crate) absent: Absent,
}

impl Clone for TextLayoutRunSlice {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextLayoutRunSlice {
    /// `SwiftUICore.Text.Layout.RunSlice.run`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "run"))]
    pub fn run(&self) -> TextLayoutRun {
        match self.absent {}
    }

    /// Sets `SwiftUICore.Text.Layout.RunSlice.run`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "run", set))]
    pub fn set_run(&mut self, value: &TextLayoutRun) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.RunSlice.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.RunSlice.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.RunSlice.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> TextLayoutRunSlice {
        let _ = index;
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.RunSlice.typographicBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typographicBounds"))]
    pub fn typographic_bounds(&self) -> TextLayoutTypographicBounds {
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.RunSlice.characterIndices`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characterIndices"))]
    pub fn character_indices(&self) -> Vec<TextLayoutCharacterIndex> {
        match self.absent {}
    }
}

/// `SwiftUICore.Text.Layout.TypographicBounds`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Text.Layout.TypographicBounds")
)]
pub struct TextLayoutTypographicBounds {
    pub(crate) absent: Absent,
}

impl Clone for TextLayoutTypographicBounds {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
