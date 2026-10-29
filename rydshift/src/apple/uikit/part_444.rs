// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextMathExpressionCompletionType {
    /// `UIKit.UITextMathExpressionCompletionType.default`.
    pub const DEFAULT: UiTextMathExpressionCompletionType = UiTextMathExpressionCompletionType(0);

    /// `UIKit.UITextMathExpressionCompletionType.no`.
    pub const NO: UiTextMathExpressionCompletionType = UiTextMathExpressionCompletionType(1);

    /// `UIKit.UITextMathExpressionCompletionType.yes`.
    pub const YES: UiTextMathExpressionCompletionType = UiTextMathExpressionCompletionType(2);
}

/// `any UIKit.UITextPasteConfigurationSupporting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextPasteConfigurationSupporting", main_actor)
)]
pub struct AnyUiTextPasteConfigurationSupporting {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextPasteConfigurationSupporting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextPasteConfigurationSupporting {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextPasteConfigurationSupporting) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UITextPasteDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextPasteDelegate", main_actor)
)]
pub struct AnyUiTextPasteDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextPasteDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextPasteDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextPasteDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiTextPasteDelegate {
    /// An object that conforms to `UIKit.UITextPasteDelegate` by `value`'s impl of `UiTextPasteDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTextPasteDelegate>(main: MainThread, value: T) -> AnyUiTextPasteDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UITextPasteDelegate`, which a type conforms to through an adapter: `AnyUiTextPasteDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UITextPasteDelegate"))]
pub trait UiTextPasteDelegate: Sized + 'static {
    /// `UIKit.UITextPasteDelegate.textPasteConfigurationSupporting(_:combineItemAttributedStrings:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "textPasteConfigurationSupporting(_:combineItemAttributedStrings:for:)"
        )
    )]
    fn text_paste_configuration_supporting_combine_item_attributed_strings_for(
        &self,
        main: MainThread,
        text_paste_configuration_supporting: AnyUiTextPasteConfigurationSupporting,
        item_strings: Vec<NsAttributedString>,
        text_range: UiTextRange,
    ) -> NsAttributedString {
        let _ = (
            text_paste_configuration_supporting,
            item_strings,
            text_range,
        );
        main.never()
    }

    /// `UIKit.UITextPasteDelegate.textPasteConfigurationSupporting(_:performPasteOf:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "textPasteConfigurationSupporting(_:performPasteOf:to:)"
        )
    )]
    fn text_paste_configuration_supporting_perform_paste_of_to(
        &self,
        main: MainThread,
        text_paste_configuration_supporting: AnyUiTextPasteConfigurationSupporting,
        attributed_string: NsAttributedString,
        text_range: UiTextRange,
    ) -> UiTextRange {
        let _ = (
            text_paste_configuration_supporting,
            attributed_string,
            text_range,
        );
        main.never()
    }

    /// `UIKit.UITextPasteDelegate.textPasteConfigurationSupporting(_:shouldAnimatePasteOf:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "textPasteConfigurationSupporting(_:shouldAnimatePasteOf:to:)"
        )
    )]
    fn text_paste_configuration_supporting_should_animate_paste_of_to(
        &self,
        main: MainThread,
        text_paste_configuration_supporting: AnyUiTextPasteConfigurationSupporting,
        attributed_string: NsAttributedString,
        text_range: UiTextRange,
    ) -> bool {
        let _ = (
            text_paste_configuration_supporting,
            attributed_string,
            text_range,
        );
        main.never()
    }

    /// `UIKit.UITextPasteDelegate.textPasteConfigurationSupporting(_:transform:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textPasteConfigurationSupporting(_:transform:)")
    )]
    fn text_paste_configuration_supporting_transform(
        &self,
        main: MainThread,
        text_paste_configuration_supporting: AnyUiTextPasteConfigurationSupporting,
        item: AnyUiTextPasteItem,
    ) {
        let _ = (text_paste_configuration_supporting, item);
        main.never()
    }
}

/// `any UIKit.UITextPasteItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextPasteItem", main_actor)
)]
pub struct AnyUiTextPasteItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextPasteItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextPasteItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextPasteItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UITextPlaceholder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextPlaceholder", main_actor)
)]
pub struct UiTextPlaceholder {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextPlaceholder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextPlaceholder {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextPlaceholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextPlaceholder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextPlaceholder) -> bool {
        let _ = other;
        match self.absent {}
    }
}
