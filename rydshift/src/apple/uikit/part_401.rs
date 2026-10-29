// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextContentType {
    /// `UIKit.UITextContentType.creditCardExpiration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "creditCardExpiration")
    )]
    pub fn credit_card_expiration(platform: Platform) -> UiTextContentType {
        platform.never()
    }

    /// `UIKit.UITextContentType.creditCardExpirationMonth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "creditCardExpirationMonth")
    )]
    pub fn credit_card_expiration_month(platform: Platform) -> UiTextContentType {
        platform.never()
    }

    /// `UIKit.UITextContentType.creditCardExpirationYear`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "creditCardExpirationYear")
    )]
    pub fn credit_card_expiration_year(platform: Platform) -> UiTextContentType {
        platform.never()
    }

    /// `UIKit.UITextContentType.creditCardType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "creditCardType"))]
    pub fn credit_card_type(platform: Platform) -> UiTextContentType {
        platform.never()
    }

    /// `UIKit.UITextContentType.cellularEID`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cellularEID"))]
    pub fn cellular_eid(platform: Platform) -> UiTextContentType {
        platform.never()
    }

    /// `UIKit.UITextContentType.cellularIMEI`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cellularIMEI"))]
    pub fn cellular_imei(platform: Platform) -> UiTextContentType {
        platform.never()
    }
}

/// `UIKit.UITextCursorDropPositionAnimator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextCursorDropPositionAnimator", main_actor)
)]
pub struct UiTextCursorDropPositionAnimator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextCursorDropPositionAnimator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextCursorDropPositionAnimator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextCursorDropPositionAnimator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextCursorDropPositionAnimator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextCursorDropPositionAnimator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextCursorDropPositionAnimator {
    /// `UIKit.UITextCursorDropPositionAnimator.setCursorVisible(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setCursorVisible(_:animated:)")
    )]
    pub fn set_cursor_visible(&self, visible: bool, animated: bool) {
        let _ = (visible, animated);
        match self.absent {}
    }

    /// `UIKit.UITextCursorDropPositionAnimator.placeCursor(at:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "placeCursor(at:animated:)"))]
    pub fn place_cursor(&self, position: Option<&UiTextPosition>, animated: bool) {
        let _ = (position, animated);
        match self.absent {}
    }

    /// `UIKit.UITextCursorDropPositionAnimator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextCursorDropPositionAnimator {
        main.never()
    }
}

/// `any UIKit.UITextCursorView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextCursorView", main_actor)
)]
pub struct AnyUiTextCursorView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextCursorView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextCursorView {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextCursorView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UITextDirection`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UITextDirection"))]
pub struct UiTextDirection {
    pub(crate) absent: Absent,
}

impl Clone for UiTextDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiTextDirection {
    /// `UIKit.UITextDirection.storage(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "storage(_:)"))]
    pub fn storage(platform: Platform, direction: UiTextStorageDirection) -> UiTextDirection {
        let _ = direction;
        platform.never()
    }

    /// `UIKit.UITextDirection.layout(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "layout(_:)"))]
    pub fn layout(platform: Platform, direction: UiTextLayoutDirection) -> UiTextDirection {
        let _ = direction;
        platform.never()
    }

    /// `UIKit.UITextDirection.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> UiTextDirection {
        let _ = raw_value;
        platform.never()
    }
}

/// `any UIKit.UITextDocumentProxy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextDocumentProxy", main_actor)
)]
pub struct AnyUiTextDocumentProxy {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextDocumentProxy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextDocumentProxy {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextDocumentProxy) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UITextDragDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextDragDelegate", main_actor)
)]
pub struct AnyUiTextDragDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextDragDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextDragDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextDragDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}
