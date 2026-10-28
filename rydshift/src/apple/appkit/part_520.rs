// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.isAccessibilityMain()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMain()"))]
    pub fn is_accessibility_main(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityMain(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityMain(_:)"))]
    pub fn set_accessibility_main(&self, accessibility_main: bool) {
        let _ = accessibility_main;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityFullScreenButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityFullScreenButton(_:)")
    )]
    pub fn set_accessibility_full_screen_button(
        &self,
        accessibility_full_screen_button: Option<&NsObject>,
    ) {
        let _ = accessibility_full_screen_button;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityGrowArea(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityGrowArea(_:)")
    )]
    pub fn set_accessibility_grow_area(&self, accessibility_grow_area: Option<&NsObject>) {
        let _ = accessibility_grow_area;
        match self.absent {}
    }

    /// `AppKit.NSView.accessibilityDocument()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityDocument()"))]
    pub fn accessibility_document(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityDocument(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDocument(_:)")
    )]
    pub fn set_accessibility_document(&self, accessibility_document: Option<&str>) {
        let _ = accessibility_document;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityDefaultButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDefaultButton(_:)")
    )]
    pub fn set_accessibility_default_button(
        &self,
        accessibility_default_button: Option<&NsObject>,
    ) {
        let _ = accessibility_default_button;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityCloseButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCloseButton(_:)")
    )]
    pub fn set_accessibility_close_button(&self, accessibility_close_button: Option<&NsObject>) {
        let _ = accessibility_close_button;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityZoomButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityZoomButton(_:)")
    )]
    pub fn set_accessibility_zoom_button(&self, accessibility_zoom_button: Option<&NsObject>) {
        let _ = accessibility_zoom_button;
        match self.absent {}
    }

    /// `AppKit.NSView.setAccessibilityMinimizeButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMinimizeButton(_:)")
    )]
    pub fn set_accessibility_minimize_button(
        &self,
        accessibility_minimize_button: Option<&NsObject>,
    ) {
        let _ = accessibility_minimize_button;
        match self.absent {}
    }
}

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
