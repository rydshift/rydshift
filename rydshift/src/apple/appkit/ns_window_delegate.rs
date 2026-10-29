// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSWindowDelegate`, which a type conforms to through an adapter: `AnyNsWindowDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSWindowDelegate"))]
pub trait NsWindowDelegate: Sized + 'static {
    /// `AppKit.NSWindowDelegate.customWindowsToEnterFullScreen(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "customWindowsToEnterFullScreen(for:)")
    )]
    fn custom_windows_to_enter_full_screen_for(
        &self,
        main: MainThread,
        window: NsWindow,
    ) -> Option<Vec<NsWindow>> {
        let _ = window;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.customWindowsToEnterFullScreen(for:on:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "customWindowsToEnterFullScreen(for:on:)")
    )]
    fn custom_windows_to_enter_full_screen_for_on(
        &self,
        main: MainThread,
        window: NsWindow,
        screen: NsScreen,
    ) -> Option<Vec<NsWindow>> {
        let _ = (window, screen);
        main.never()
    }

    /// `AppKit.NSWindowDelegate.customWindowsToExitFullScreen(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "customWindowsToExitFullScreen(for:)")
    )]
    fn custom_windows_to_exit_full_screen(
        &self,
        main: MainThread,
        window: NsWindow,
    ) -> Option<Vec<NsWindow>> {
        let _ = window;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.previewRepresentableActivityItems(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "previewRepresentableActivityItems(for:)")
    )]
    fn preview_representable_activity_items(
        &self,
        main: MainThread,
        window: NsWindow,
    ) -> Option<Vec<AnyNsPreviewRepresentableActivityItem>> {
        let _ = window;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidBecomeKey(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowDidBecomeKey(_:)"))]
    fn window_did_become_key(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidBecomeMain(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidBecomeMain(_:)")
    )]
    fn window_did_become_main(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidChangeBackingProperties(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidChangeBackingProperties(_:)")
    )]
    fn window_did_change_backing_properties(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidChangeOcclusionState(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidChangeOcclusionState(_:)")
    )]
    fn window_did_change_occlusion_state(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidChangeScreen(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidChangeScreen(_:)")
    )]
    fn window_did_change_screen(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidChangeScreenProfile(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidChangeScreenProfile(_:)")
    )]
    fn window_did_change_screen_profile(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.window(_:didDecodeRestorableState:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "window(_:didDecodeRestorableState:)")
    )]
    fn window_did_decode_restorable_state(
        &self,
        main: MainThread,
        window: NsWindow,
        state: NsCoder,
    ) {
        let _ = (window, state);
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidDeminiaturize(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidDeminiaturize(_:)")
    )]
    fn window_did_deminiaturize(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidEndLiveResize(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidEndLiveResize(_:)")
    )]
    fn window_did_end_live_resize(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidEndSheet(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowDidEndSheet(_:)"))]
    fn window_did_end_sheet(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidEnterFullScreen(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidEnterFullScreen(_:)")
    )]
    fn window_did_enter_full_screen(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidEnterVersionBrowser(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidEnterVersionBrowser(_:)")
    )]
    fn window_did_enter_version_browser(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidExitFullScreen(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidExitFullScreen(_:)")
    )]
    fn window_did_exit_full_screen(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidExitVersionBrowser(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidExitVersionBrowser(_:)")
    )]
    fn window_did_exit_version_browser(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidExpose(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowDidExpose(_:)"))]
    fn window_did_expose(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidFailToEnterFullScreen(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidFailToEnterFullScreen(_:)")
    )]
    fn window_did_fail_to_enter_full_screen(&self, main: MainThread, window: NsWindow) {
        let _ = window;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidFailToExitFullScreen(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidFailToExitFullScreen(_:)")
    )]
    fn window_did_fail_to_exit_full_screen(&self, main: MainThread, window: NsWindow) {
        let _ = window;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidMiniaturize(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidMiniaturize(_:)")
    )]
    fn window_did_miniaturize(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidMove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowDidMove(_:)"))]
    fn window_did_move(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidResignKey(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowDidResignKey(_:)"))]
    fn window_did_resign_key(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidResignMain(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowDidResignMain(_:)")
    )]
    fn window_did_resign_main(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidResize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowDidResize(_:)"))]
    fn window_did_resize(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowDidUpdate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowDidUpdate(_:)"))]
    fn window_did_update(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowForSharingRequest(from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowForSharingRequest(from:)")
    )]
    fn window_for_sharing_request(&self, main: MainThread, window: NsWindow) -> Option<NsWindow> {
        let _ = window;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowShouldClose(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowShouldClose(_:)"))]
    fn window_should_close(&self, main: MainThread, sender: NsWindow) -> bool {
        let _ = sender;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.window(_:shouldDragDocumentWith:from:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "window(_:shouldDragDocumentWith:from:with:)")
    )]
    fn window_should_drag_document_with_from_with(
        &self,
        main: MainThread,
        window: NsWindow,
        event: NsEvent,
        drag_image_location: CgPoint,
        pasteboard: NsPasteboard,
    ) -> bool {
        let _ = (window, event, drag_image_location, pasteboard);
        main.never()
    }

    /// `AppKit.NSWindowDelegate.window(_:shouldPopUpDocumentPathMenu:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "window(_:shouldPopUpDocumentPathMenu:)")
    )]
    fn window_should_pop_up_document_path_menu(
        &self,
        main: MainThread,
        window: NsWindow,
        menu: NsMenu,
    ) -> bool {
        let _ = (window, menu);
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowShouldZoom(_:toFrame:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowShouldZoom(_:toFrame:)")
    )]
    fn window_should_zoom(&self, main: MainThread, window: NsWindow, new_frame: CgRect) -> bool {
        let _ = (window, new_frame);
        main.never()
    }

    /// `AppKit.NSWindowDelegate.window(_:startCustomAnimationToEnterFullScreenOn:withDuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "window(_:startCustomAnimationToEnterFullScreenOn:withDuration:)"
        )
    )]
    fn window_start_custom_animation_to_enter_full_screen_on_with_duration(
        &self,
        main: MainThread,
        window: NsWindow,
        screen: NsScreen,
        duration: f64,
    ) {
        let _ = (window, screen, duration);
        main.never()
    }

    /// `AppKit.NSWindowDelegate.window(_:startCustomAnimationToEnterFullScreenWithDuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "window(_:startCustomAnimationToEnterFullScreenWithDuration:)"
        )
    )]
    fn window_start_custom_animation_to_enter_full_screen_with_duration(
        &self,
        main: MainThread,
        window: NsWindow,
        duration: f64,
    ) {
        let _ = (window, duration);
        main.never()
    }

    /// `AppKit.NSWindowDelegate.window(_:startCustomAnimationToExitFullScreenWithDuration:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "window(_:startCustomAnimationToExitFullScreenWithDuration:)"
        )
    )]
    fn window_start_custom_animation_to_exit_full_screen_with_duration(
        &self,
        main: MainThread,
        window: NsWindow,
        duration: f64,
    ) {
        let _ = (window, duration);
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowWillBeginSheet(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowWillBeginSheet(_:)")
    )]
    fn window_will_begin_sheet(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowWillClose(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowWillClose(_:)"))]
    fn window_will_close(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.window(_:willEncodeRestorableState:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "window(_:willEncodeRestorableState:)")
    )]
    fn window_will_encode_restorable_state(
        &self,
        main: MainThread,
        window: NsWindow,
        state: NsCoder,
    ) {
        let _ = (window, state);
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowWillEnterFullScreen(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowWillEnterFullScreen(_:)")
    )]
    fn window_will_enter_full_screen(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowWillEnterVersionBrowser(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowWillEnterVersionBrowser(_:)")
    )]
    fn window_will_enter_version_browser(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowWillExitFullScreen(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowWillExitFullScreen(_:)")
    )]
    fn window_will_exit_full_screen(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowWillExitVersionBrowser(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowWillExitVersionBrowser(_:)")
    )]
    fn window_will_exit_version_browser(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowWillMiniaturize(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowWillMiniaturize(_:)")
    )]
    fn window_will_miniaturize(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowWillMove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "windowWillMove(_:)"))]
    fn window_will_move(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.window(_:willPositionSheet:using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "window(_:willPositionSheet:using:)")
    )]
    fn window_will_position_sheet_using(
        &self,
        main: MainThread,
        window: NsWindow,
        sheet: NsWindow,
        rect: CgRect,
    ) -> CgRect {
        let _ = (window, sheet, rect);
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowWillResize(_:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowWillResize(_:to:)")
    )]
    fn window_will_resize(&self, main: MainThread, sender: NsWindow, frame_size: CgSize) -> CgSize {
        let _ = (sender, frame_size);
        main.never()
    }

    /// `AppKit.NSWindowDelegate.window(_:willResizeForVersionBrowserWithMaxPreferredSize:maxAllowedSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "window(_:willResizeForVersionBrowserWithMaxPreferredSize:maxAllowedSize:)"
        )
    )]
    fn window_will_resize_for_version_browser_with_max_preferred_size_max_allowed_size(
        &self,
        main: MainThread,
        window: NsWindow,
        max_preferred_frame_size: CgSize,
        max_allowed_frame_size: CgSize,
    ) -> CgSize {
        let _ = (window, max_preferred_frame_size, max_allowed_frame_size);
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowWillReturnUndoManager(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowWillReturnUndoManager(_:)")
    )]
    fn window_will_return_undo_manager(
        &self,
        main: MainThread,
        window: NsWindow,
    ) -> Option<UndoManager> {
        let _ = window;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowWillStartLiveResize(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowWillStartLiveResize(_:)")
    )]
    fn window_will_start_live_resize(&self, main: MainThread, notification: Notification) {
        let _ = notification;
        main.never()
    }

    /// `AppKit.NSWindowDelegate.window(_:willUseFullScreenContentSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "window(_:willUseFullScreenContentSize:)")
    )]
    fn window_will_use_full_screen_content_size(
        &self,
        main: MainThread,
        window: NsWindow,
        proposed_size: CgSize,
    ) -> CgSize {
        let _ = (window, proposed_size);
        main.never()
    }

    /// `AppKit.NSWindowDelegate.window(_:willUseFullScreenPresentationOptions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "window(_:willUseFullScreenPresentationOptions:)")
    )]
    fn window_will_use_full_screen_presentation_options(
        &self,
        main: MainThread,
        window: NsWindow,
        proposed_options: NsApplicationPresentationOptions,
    ) -> NsApplicationPresentationOptions {
        let _ = (window, proposed_options);
        main.never()
    }

    /// `AppKit.NSWindowDelegate.windowWillUseStandardFrame(_:defaultFrame:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "windowWillUseStandardFrame(_:defaultFrame:)")
    )]
    fn window_will_use_standard_frame(
        &self,
        main: MainThread,
        window: NsWindow,
        new_frame: CgRect,
    ) -> CgRect {
        let _ = (window, new_frame);
        main.never()
    }
}
