// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UILetterformAwareAdjusting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UILetterformAwareAdjusting", main_actor)
)]
pub struct AnyUiLetterformAwareAdjusting {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiLetterformAwareAdjusting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiLetterformAwareAdjusting {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiLetterformAwareAdjusting) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UILetterformAwareSizingRule`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UILetterformAwareSizingRule")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiLetterformAwareSizingRule(pub isize);

impl UiLetterformAwareSizingRule {
    /// `UIKit.UILetterformAwareSizingRule.typographic`.
    pub const TYPOGRAPHIC: UiLetterformAwareSizingRule = UiLetterformAwareSizingRule(0);

    /// `UIKit.UILetterformAwareSizingRule.oversize`.
    pub const OVERSIZE: UiLetterformAwareSizingRule = UiLetterformAwareSizingRule(1);
}

/// `UIKit.UILexicon`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UILexicon", main_actor))]
pub struct UiLexicon {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiLexicon {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiLexicon {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UILexicon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiLexicon> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiLexicon) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiLexicon {
    /// `UIKit.UILexicon.entries`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "entries"))]
    pub fn entries(&self) -> Vec<UiLexiconEntry> {
        match self.absent {}
    }

    /// `UIKit.UILexicon.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiLexicon {
        main.never()
    }
}

/// `UIKit.UILexiconEntry`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UILexiconEntry", main_actor)
)]
pub struct UiLexiconEntry {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiLexiconEntry {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiLexiconEntry {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UILexiconEntry`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiLexiconEntry> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiLexiconEntry) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiLexiconEntry {
    /// `UIKit.UILexiconEntry.documentText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentText"))]
    pub fn document_text(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UILexiconEntry.userInput`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "userInput"))]
    pub fn user_input(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UILexiconEntry.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiLexiconEntry {
        main.never()
    }
}

/// `UIKit.UIListContentConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIListContentConfiguration")
)]
pub struct UiListContentConfiguration {
    pub(crate) absent: Absent,
}

impl Clone for UiListContentConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
