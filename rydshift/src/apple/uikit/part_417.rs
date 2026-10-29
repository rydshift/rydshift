// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl AnyUiTextDragDelegate {
    /// An object that conforms to `UIKit.UITextDragDelegate` by `value`'s impl of `UiTextDragDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTextDragDelegate>(main: MainThread, value: T) -> AnyUiTextDragDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UITextDragDelegate`, which a type conforms to through an adapter: `AnyUiTextDragDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UITextDragDelegate"))]
pub trait UiTextDragDelegate: Sized + 'static {}

/// `UIKit.UITextDragOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITextDragOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextDragOptions(pub isize);

impl std::ops::BitOr for UiTextDragOptions {
    type Output = UiTextDragOptions;

    fn bitor(self, other: UiTextDragOptions) -> UiTextDragOptions {
        UiTextDragOptions(self.0 | other.0)
    }
}

impl UiTextDragOptions {
    /// `UIKit.UITextDragOptions.stripTextColorFromPreviews`.
    pub const STRIP_TEXT_COLOR_FROM_PREVIEWS: UiTextDragOptions = UiTextDragOptions(1);
}

/// `UIKit.UITextDragPreviewRenderer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextDragPreviewRenderer", main_actor)
)]
pub struct UiTextDragPreviewRenderer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextDragPreviewRenderer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextDragPreviewRenderer {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextDragPreviewRenderer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextDragPreviewRenderer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextDragPreviewRenderer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTextDragPreviewRenderer {
    /// `UIKit.UITextDragPreviewRenderer.init(layoutManager:range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(layoutManager:range:)"))]
    pub fn with_layout_manager_range(
        main: MainThread,
        layout_manager: &NsLayoutManager,
        range: NsRange,
    ) -> UiTextDragPreviewRenderer {
        let _ = (layout_manager, range);
        main.never()
    }

    /// `UIKit.UITextDragPreviewRenderer.init(layoutManager:range:unifyRects:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(layoutManager:range:unifyRects:)")
    )]
    pub fn with_layout_manager_range_unify_rects(
        main: MainThread,
        layout_manager: &NsLayoutManager,
        range: NsRange,
        unify_rects: bool,
    ) -> UiTextDragPreviewRenderer {
        let _ = (layout_manager, range, unify_rects);
        main.never()
    }

    /// `UIKit.UITextDragPreviewRenderer.layoutManager`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutManager"))]
    pub fn layout_manager(&self) -> NsLayoutManager {
        match self.absent {}
    }

    /// `UIKit.UITextDragPreviewRenderer.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> UiImage {
        match self.absent {}
    }

    /// `UIKit.UITextDragPreviewRenderer.firstLineRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstLineRect"))]
    pub fn first_line_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UITextDragPreviewRenderer.bodyRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bodyRect"))]
    pub fn body_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UITextDragPreviewRenderer.lastLineRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastLineRect"))]
    pub fn last_line_rect(&self) -> CgRect {
        match self.absent {}
    }
}
