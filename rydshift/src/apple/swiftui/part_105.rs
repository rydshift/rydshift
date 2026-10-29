// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl TextInputDictationActivation {
    /// `SwiftUI.TextInputDictationActivation.onSelect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "onSelect",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn on_select(platform: Platform) -> TextInputDictationActivation {
        platform.never()
    }

    /// `SwiftUI.TextInputDictationActivation.onLook`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "onLook", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn on_look(platform: Platform) -> TextInputDictationActivation {
        platform.never()
    }
}

/// `SwiftUI.TextInputDictationBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.TextInputDictationBehavior",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct TextInputDictationBehavior {
    pub(crate) absent: Absent,
}

impl Clone for TextInputDictationBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextInputDictationBehavior {
    /// `SwiftUI.TextInputDictationBehavior.automatic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "automatic",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn automatic(platform: Platform) -> TextInputDictationBehavior {
        platform.never()
    }

    /// `SwiftUI.TextInputDictationBehavior.inline(activation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "inline(activation:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn inline(
        platform: Platform,
        activation: &TextInputDictationActivation,
    ) -> TextInputDictationBehavior {
        let _ = activation;
        platform.never()
    }
}

/// `SwiftUICore.Text.Layout`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUICore.Text.Layout"))]
pub struct TextLayout {
    pub(crate) absent: Absent,
}

impl Clone for TextLayout {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextLayout {
    /// `SwiftUICore.Text.Layout.isTruncated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTruncated"))]
    pub fn is_truncated(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.startIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startIndex"))]
    pub fn start_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.endIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "endIndex"))]
    pub fn end_index(&self) -> isize {
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.subscript(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(subscript = "subscript(_:)"))]
    pub fn get(&self, index: isize) -> TextLayoutLine {
        let _ = index;
        match self.absent {}
    }
}

/// `SwiftUICore.Text.Layout.CharacterIndex`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Text.Layout.CharacterIndex")
)]
pub struct TextLayoutCharacterIndex {
    pub(crate) absent: Absent,
}

impl Clone for TextLayoutCharacterIndex {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextLayoutCharacterIndex {
    /// `SwiftUICore.Text.Layout.CharacterIndex.advanced(by:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "advanced(by:)"))]
    pub fn advanced(&self, n: isize) -> TextLayoutCharacterIndex {
        let _ = n;
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.CharacterIndex.distance(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "distance(to:)"))]
    pub fn distance(&self, other: &TextLayoutCharacterIndex) -> isize {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.CharacterIndex.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `SwiftUICore.Text.Layout.DrawingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Text.Layout.DrawingOptions")
)]
pub struct TextLayoutDrawingOptions {
    pub(crate) absent: Absent,
}

impl Clone for TextLayoutDrawingOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextLayoutDrawingOptions {
    /// `SwiftUICore.Text.Layout.DrawingOptions.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> u32 {
        match self.absent {}
    }

    /// `SwiftUICore.Text.Layout.DrawingOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u32) -> TextLayoutDrawingOptions {
        let _ = raw_value;
        platform.never()
    }

    /// `SwiftUICore.Text.Layout.DrawingOptions.disablesSubpixelQuantization`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disablesSubpixelQuantization")
    )]
    pub fn disables_subpixel_quantization(platform: Platform) -> TextLayoutDrawingOptions {
        platform.never()
    }
}

/// `SwiftUICore.Text.LayoutKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUICore.Text.LayoutKey")
)]
pub struct TextLayoutKey {
    pub(crate) absent: Absent,
}

impl Clone for TextLayoutKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TextLayoutKey {
    /// `SwiftUICore.Text.LayoutKey.defaultValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultValue"))]
    pub fn default_value(platform: Platform) -> Vec<TextLayoutKeyAnchoredLayout> {
        platform.never()
    }
}
