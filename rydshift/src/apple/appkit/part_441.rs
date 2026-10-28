// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTokenFieldCell {
    /// `AppKit.NSTokenFieldCell.tokenStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokenStyle"))]
    pub fn token_style(&self) -> NsTokenFieldTokenStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTokenFieldCell.tokenStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokenStyle", set))]
    pub fn set_token_style(&self, value: NsTokenFieldTokenStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTokenFieldCell.completionDelay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completionDelay"))]
    pub fn completion_delay(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTokenFieldCell.completionDelay`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "completionDelay", set))]
    pub fn set_completion_delay(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTokenFieldCell.defaultCompletionDelay`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultCompletionDelay")
    )]
    pub fn default_completion_delay(main: MainThread) -> f64 {
        main.never()
    }

    /// `AppKit.NSTokenFieldCell.tokenizingCharacterSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tokenizingCharacterSet"))]
    pub fn tokenizing_character_set(&self) -> Option<CharacterSet> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTokenFieldCell.tokenizingCharacterSet`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tokenizingCharacterSet", set)
    )]
    pub fn set_tokenizing_character_set(&self, value: Option<&CharacterSet>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTokenFieldCell.defaultTokenizingCharacterSet`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultTokenizingCharacterSet")
    )]
    pub fn default_tokenizing_character_set(main: MainThread) -> CharacterSet {
        main.never()
    }

    /// `AppKit.NSTokenFieldCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsTokenFieldCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSTokenFieldCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsTokenFieldCell {
        let _ = coder;
        main.never()
    }
}

impl NsTokenFieldCell {
    /// `AppKit.NSTokenFieldCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTokenFieldCell {
        main.never()
    }
}

/// `AppKit.NSTokenField.TokenStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTokenField.TokenStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTokenFieldTokenStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rounded"))]
    Rounded,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "squared"))]
    Squared,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "plainSquared"))]
    PlainSquared,
}

/// `AppKit.NSToolbar`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSToolbar", main_actor))]
pub struct NsToolbar {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsToolbar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsToolbar {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSToolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsToolbar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsToolbar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsToolbar {
    /// `AppKit.NSToolbar.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsToolbar {
        main.never()
    }

    /// `AppKit.NSToolbar.insertItem(withItemIdentifier:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertItem(withItemIdentifier:at:)")
    )]
    pub fn insert_item(&self, item_identifier: &NsToolbarItemIdentifier, index: isize) {
        let _ = (item_identifier, index);
        match self.absent {}
    }

    /// `AppKit.NSToolbar.removeItem(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(at:)"))]
    pub fn remove_item_at(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.removeItem(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeItem(identifier:)"))]
    pub fn remove_item_identifier(&self, item_identifier: &NsToolbarItemIdentifier) {
        let _ = item_identifier;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.isVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVisible"))]
    pub fn is_visible(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbar.isVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVisible", set))]
    pub fn set_is_visible(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.runCustomizationPalette(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "runCustomizationPalette(_:)"))]
    pub fn run_customization_palette(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSToolbar.customizationPaletteIsRunning`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customizationPaletteIsRunning")
    )]
    pub fn customization_palette_is_running(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSToolbar.displayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayMode"))]
    pub fn display_mode(&self) -> NsToolbarDisplayMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbar.displayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayMode", set))]
    pub fn set_display_mode(&self, value: NsToolbarDisplayMode) {
        let _ = value;
        match self.absent {}
    }
}
