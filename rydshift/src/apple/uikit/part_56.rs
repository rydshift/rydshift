// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyUiAccessibilityReadingContent {
    /// An object that conforms to `UIKit.UIAccessibilityReadingContent` by `value`'s impl of `UiAccessibilityReadingContent`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiAccessibilityReadingContent>(
        main: MainThread,
        value: T,
    ) -> AnyUiAccessibilityReadingContent {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIAccessibilityReadingContent`, which a type conforms to through an adapter: `AnyUiAccessibilityReadingContent::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIAccessibilityReadingContent")
)]
pub trait UiAccessibilityReadingContent: Sized + 'static {
    optional_requirement!("accessibilityAttributedContent(forLineNumber:)" fn accessibility_attributed_content(&self, main: MainThread, line_number: isize) -> Option<NsAttributedString>);
    optional_requirement!("accessibilityAttributedPageContent()" fn accessibility_attributed_page_content(&self, main: MainThread) -> Option<NsAttributedString>);

    /// `UIKit.UIAccessibilityReadingContent.accessibilityContent(forLineNumber:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityContent(forLineNumber:)")
    )]
    fn accessibility_content(&self, main: MainThread, line_number: isize) -> Option<String>;

    /// `UIKit.UIAccessibilityReadingContent.accessibilityFrame(forLineNumber:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityFrame(forLineNumber:)")
    )]
    fn accessibility_frame(&self, main: MainThread, line_number: isize) -> CgRect;

    /// `UIKit.UIAccessibilityReadingContent.accessibilityLineNumber(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityLineNumber(for:)")
    )]
    fn accessibility_line_number(&self, main: MainThread, point: CgPoint) -> isize;

    /// `UIKit.UIAccessibilityReadingContent.accessibilityPageContent()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "accessibilityPageContent()")
    )]
    fn accessibility_page_content(&self, main: MainThread) -> Option<String>;
}

/// `UIKit.UIAccessibilityScrollDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIAccessibilityScrollDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAccessibilityScrollDirection(pub isize);

impl UiAccessibilityScrollDirection {
    /// `UIKit.UIAccessibilityScrollDirection.right`.
    pub const RIGHT: UiAccessibilityScrollDirection = UiAccessibilityScrollDirection(1);

    /// `UIKit.UIAccessibilityScrollDirection.left`.
    pub const LEFT: UiAccessibilityScrollDirection = UiAccessibilityScrollDirection(2);

    /// `UIKit.UIAccessibilityScrollDirection.up`.
    pub const UP: UiAccessibilityScrollDirection = UiAccessibilityScrollDirection(3);

    /// `UIKit.UIAccessibilityScrollDirection.down`.
    pub const DOWN: UiAccessibilityScrollDirection = UiAccessibilityScrollDirection(4);

    /// `UIKit.UIAccessibilityScrollDirection.next`.
    pub const NEXT: UiAccessibilityScrollDirection = UiAccessibilityScrollDirection(5);

    /// `UIKit.UIAccessibilityScrollDirection.previous`.
    pub const PREVIOUS: UiAccessibilityScrollDirection = UiAccessibilityScrollDirection(6);
}

/// `UIKit.UIAccessibilityTextualContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIAccessibilityTextualContext")
)]
pub struct UiAccessibilityTextualContext {
    pub(crate) absent: Absent,
}

impl Clone for UiAccessibilityTextualContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiAccessibilityTextualContext {
    /// `UIKit.UIAccessibilityTextualContext.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UiAccessibilityTextualContext {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiAccessibilityTextualContext {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.wordProcessing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wordProcessing"))]
    pub fn word_processing(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.narrative`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrative"))]
    pub fn narrative(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.messaging`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "messaging"))]
    pub fn messaging(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.spreadsheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "spreadsheet"))]
    pub fn spreadsheet(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.fileSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileSystem"))]
    pub fn file_system(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.sourceCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sourceCode"))]
    pub fn source_code(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.console`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "console"))]
    pub fn console(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }
}

/// `UIKit.UIAccessibilityTraits`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIAccessibilityTraits")
)]
pub struct UiAccessibilityTraits {
    pub(crate) absent: Absent,
}

impl Clone for UiAccessibilityTraits {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
