// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsClipView {
    /// `AppKit.NSClipView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSClipView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSClipView.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground"))]
    pub fn draws_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSClipView.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground", set))]
    pub fn set_draws_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSClipView.documentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentView"))]
    pub fn document_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSClipView.documentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentView", set))]
    pub fn set_document_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSClipView.documentRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentRect"))]
    pub fn document_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSClipView.documentCursor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentCursor"))]
    pub fn document_cursor(&self) -> Option<NsCursor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSClipView.documentCursor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentCursor", set))]
    pub fn set_document_cursor(&self, value: Option<&NsCursor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSClipView.documentVisibleRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentVisibleRect"))]
    pub fn document_visible_rect(&self) -> CgRect {
        match self.absent {}
    }
}

impl NsClipView {
    /// `AppKit.NSClipView.viewFrameChanged(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewFrameChanged(_:)"))]
    pub fn view_frame_changed(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSClipView.viewBoundsChanged(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewBoundsChanged(_:)"))]
    pub fn view_bounds_changed(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSClipView.autoscroll(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "autoscroll(with:)"))]
    pub fn autoscroll(&self, event: &NsEvent) -> bool {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSClipView.scroll(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scroll(to:)"))]
    pub fn scroll(&self, new_origin: CgPoint) {
        let _ = new_origin;
        match self.absent {}
    }

    /// `AppKit.NSClipView.constrainBoundsRect(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "constrainBoundsRect(_:)"))]
    pub fn constrain_bounds_rect(&self, proposed_bounds: CgRect) -> CgRect {
        let _ = proposed_bounds;
        match self.absent {}
    }

    /// `AppKit.NSClipView.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets"))]
    pub fn content_insets(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// Sets `AppKit.NSClipView.contentInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentInsets", set))]
    pub fn set_content_insets(&self, value: NsEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSClipView.automaticallyAdjustsContentInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyAdjustsContentInsets")
    )]
    pub fn automatically_adjusts_content_insets(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSClipView.automaticallyAdjustsContentInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyAdjustsContentInsets", set)
    )]
    pub fn set_automatically_adjusts_content_insets(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSClipView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsClipView {
        let _ = frame_rect;
        main.never()
    }
}

impl NsClipView {
    /// `AppKit.NSClipView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsClipView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSClipView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsClipView {
        main.never()
    }
}

/// `AppKit.NSCollectionElementCategory`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSCollectionElementCategory")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsCollectionElementCategory {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "item"))]
    Item,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "supplementaryView"))]
    SupplementaryView,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "decorationView"))]
    DecorationView,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "interItemGap"))]
    InterItemGap,
}

/// `AppKit.NSCollectionLayoutAnchor`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSCollectionLayoutAnchor", main_actor)
)]
pub struct NsCollectionLayoutAnchor {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsCollectionLayoutAnchor {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsCollectionLayoutAnchor {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSCollectionLayoutAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsCollectionLayoutAnchor> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsCollectionLayoutAnchor) -> bool {
        let _ = other;
        match self.absent {}
    }
}
