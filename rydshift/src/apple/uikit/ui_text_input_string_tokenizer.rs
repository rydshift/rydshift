// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITextInputStringTokenizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextInputStringTokenizer", main_actor)
)]
pub struct UiTextInputStringTokenizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextInputStringTokenizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextInputStringTokenizer {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextInputStringTokenizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextInputStringTokenizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextInputStringTokenizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextInputStringTokenizer {
    /// `UIKit.UITextInputStringTokenizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextInputStringTokenizer {
        main.never()
    }

    /// `UIKit.UITextInputStringTokenizer.rangeEnclosingPosition(_:with:inDirection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rangeEnclosingPosition(_:with:inDirection:)")
    )]
    pub fn range_enclosing_position(
        &self,
        position: &UiTextPosition,
        granularity: UiTextGranularity,
        direction: &UiTextDirection,
    ) -> Option<UiTextRange> {
        let _ = (position, granularity, direction);
        match self.absent {}
    }

    /// `UIKit.UITextInputStringTokenizer.isPosition(_:atBoundary:inDirection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isPosition(_:atBoundary:inDirection:)")
    )]
    pub fn is_position_at_boundary_in_direction(
        &self,
        position: &UiTextPosition,
        granularity: UiTextGranularity,
        direction: &UiTextDirection,
    ) -> bool {
        let _ = (position, granularity, direction);
        match self.absent {}
    }

    /// `UIKit.UITextInputStringTokenizer.position(from:toBoundary:inDirection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "position(from:toBoundary:inDirection:)")
    )]
    pub fn position(
        &self,
        position: &UiTextPosition,
        granularity: UiTextGranularity,
        direction: &UiTextDirection,
    ) -> Option<UiTextPosition> {
        let _ = (position, granularity, direction);
        match self.absent {}
    }

    /// `UIKit.UITextInputStringTokenizer.isPosition(_:withinTextUnit:inDirection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isPosition(_:withinTextUnit:inDirection:)")
    )]
    pub fn is_position_within_text_unit_in_direction(
        &self,
        position: &UiTextPosition,
        granularity: UiTextGranularity,
        direction: &UiTextDirection,
    ) -> bool {
        let _ = (position, granularity, direction);
        match self.absent {}
    }
}

/// `any UIKit.UITextInputTokenizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextInputTokenizer", main_actor)
)]
pub struct AnyUiTextInputTokenizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextInputTokenizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextInputTokenizer {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextInputTokenizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiTextInputTokenizer {
    /// An object that conforms to `UIKit.UITextInputTokenizer` by `value`'s impl of `UiTextInputTokenizer`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTextInputTokenizer>(main: MainThread, value: T) -> AnyUiTextInputTokenizer {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UITextInputTokenizer`, which a type conforms to through an adapter: `AnyUiTextInputTokenizer::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UITextInputTokenizer"))]
pub trait UiTextInputTokenizer: Sized + 'static {
    /// `UIKit.UITextInputTokenizer.isPosition(_:atBoundary:inDirection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "isPosition(_:atBoundary:inDirection:)")
    )]
    fn is_position_at_boundary_in_direction(
        &self,
        main: MainThread,
        position: UiTextPosition,
        granularity: UiTextGranularity,
        direction: UiTextDirection,
    ) -> bool;

    /// `UIKit.UITextInputTokenizer.isPosition(_:withinTextUnit:inDirection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "isPosition(_:withinTextUnit:inDirection:)")
    )]
    fn is_position_within_text_unit_in_direction(
        &self,
        main: MainThread,
        position: UiTextPosition,
        granularity: UiTextGranularity,
        direction: UiTextDirection,
    ) -> bool;

    /// `UIKit.UITextInputTokenizer.position(from:toBoundary:inDirection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "position(from:toBoundary:inDirection:)")
    )]
    fn position(
        &self,
        main: MainThread,
        position: UiTextPosition,
        granularity: UiTextGranularity,
        direction: UiTextDirection,
    ) -> Option<UiTextPosition>;

    /// `UIKit.UITextInputTokenizer.rangeEnclosingPosition(_:with:inDirection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "rangeEnclosingPosition(_:with:inDirection:)")
    )]
    fn range_enclosing_position(
        &self,
        main: MainThread,
        position: UiTextPosition,
        granularity: UiTextGranularity,
        direction: UiTextDirection,
    ) -> Option<UiTextRange>;
}

/// `any UIKit.UITextInputTraits`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextInputTraits", main_actor)
)]
pub struct AnyUiTextInputTraits {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextInputTraits {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextInputTraits {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextInputTraits) -> bool {
        let _ = other;
        match self.absent {}
    }
}
