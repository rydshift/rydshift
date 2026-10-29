// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.isAccessibilityMinimized()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMinimized()"))]
    pub fn is_accessibility_minimized(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityMinimized(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMinimized(_:)")
    )]
    pub fn set_accessibility_minimized(&self, accessibility_minimized: bool) {
        let _ = accessibility_minimized;
        match self.absent {}
    }

    /// `AppKit.NSView.accessibilityCustomActions()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityCustomActions()")
    )]
    pub fn accessibility_custom_actions(&self) -> Option<Vec<NsAccessibilityCustomAction>> {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityCustomActions(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCustomActions(_:)")
    )]
    pub fn set_accessibility_custom_actions(
        &self,
        accessibility_custom_actions: Option<&[&NsAccessibilityCustomAction]>,
    ) {
        let _ = accessibility_custom_actions;
        match self.absent {}
    }

    /// `AppKit.NSView.animator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animator()"))]
    pub fn animator(&self) -> NsView {
        match self.absent {}
    }

    /// `AppKit.NSView.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance"))]
    pub fn appearance(&self) -> Option<NsAppearance> {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance", set))]
    pub fn set_appearance(&self, value: Option<&NsAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.effectiveAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "effectiveAppearance"))]
    pub fn effective_appearance(&self) -> NsAppearance {
        match self.absent {}
    }

    /// `AppKit.NSView.draggingEntered(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draggingEntered(_:)"))]
    pub fn dragging_entered(&self, sender: &AnyNsDraggingInfo) -> NsDragOperation {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSView.draggingUpdated(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draggingUpdated(_:)"))]
    pub fn dragging_updated(&self, sender: &AnyNsDraggingInfo) -> NsDragOperation {
        let _ = sender;
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.draggingExited(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draggingExited(_:)"))]
    pub fn dragging_exited(&self, sender: Option<&AnyNsDraggingInfo>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSView.prepareForDragOperation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareForDragOperation(_:)"))]
    pub fn prepare_for_drag_operation(&self, sender: &AnyNsDraggingInfo) -> bool {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSView.performDragOperation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performDragOperation(_:)"))]
    pub fn perform_drag_operation(&self, sender: &AnyNsDraggingInfo) -> bool {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSView.concludeDragOperation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "concludeDragOperation(_:)"))]
    pub fn conclude_drag_operation(&self, sender: Option<&AnyNsDraggingInfo>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSView.draggingEnded(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draggingEnded(_:)"))]
    pub fn dragging_ended(&self, sender: &AnyNsDraggingInfo) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSView.wantsPeriodicDraggingUpdates()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "wantsPeriodicDraggingUpdates()")
    )]
    pub fn wants_periodic_dragging_updates(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.updateDraggingItemsForDrag(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateDraggingItemsForDrag(_:)")
    )]
    pub fn update_dragging_items_for_drag(&self, sender: Option<&AnyNsDraggingInfo>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSView.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> Option<NsUserInterfaceItemIdentifier> {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: Option<&NsUserInterfaceItemIdentifier>) {
        let _ = value;
        match self.absent {}
    }
}

/// `AppKit.NSViewAnimation`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSViewAnimation"))]
pub struct NsViewAnimation {
    pub(crate) absent: Absent,
}

impl Clone for NsViewAnimation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsViewAnimation {
    /// The value as a `AppKit.NSAnimation`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_animation(&self) -> NsAnimation {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSViewAnimation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsViewAnimation> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsViewAnimation) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsViewAnimation {
    /// `AppKit.NSViewAnimation.init(duration:animationCurve:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(duration:animationCurve:)")
    )]
    pub fn with_duration_animation_curve(
        platform: Platform,
        duration: f64,
        animation_curve: NsAnimationCurve,
    ) -> NsViewAnimation {
        let _ = (duration, animation_curve);
        platform.never()
    }

    /// `AppKit.NSViewAnimation.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsViewAnimation> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSViewAnimation.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsViewAnimation {
        platform.never()
    }
}

/// `AppKit.NSViewAnimation.EffectName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSViewAnimation.EffectName")
)]
pub struct NsViewAnimationEffectName {
    pub(crate) absent: Absent,
}

impl Clone for NsViewAnimationEffectName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
