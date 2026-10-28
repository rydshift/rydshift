// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSWindowDelegate`, which a type conforms to through an adapter: `AnyNsWindowDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSWindowDelegate"))]
pub trait NsWindowDelegate: Sized + 'static {
    optional_requirement!("customWindowsToEnterFullScreen(for:)" fn custom_windows_to_enter_full_screen_for(&self, main: MainThread, window: NsWindow) -> Option<Vec<NsWindow>>);
    optional_requirement!("customWindowsToEnterFullScreen(for:on:)" fn custom_windows_to_enter_full_screen_for_on(&self, main: MainThread, window: NsWindow, screen: NsScreen) -> Option<Vec<NsWindow>>);
    optional_requirement!("customWindowsToExitFullScreen(for:)" fn custom_windows_to_exit_full_screen(&self, main: MainThread, window: NsWindow) -> Option<Vec<NsWindow>>);
    optional_requirement!("previewRepresentableActivityItems(for:)" fn preview_representable_activity_items(&self, main: MainThread, window: NsWindow) -> Option<Vec<AnyNsPreviewRepresentableActivityItem>>);
    optional_requirement!("windowDidBecomeKey(_:)" fn window_did_become_key(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidBecomeMain(_:)" fn window_did_become_main(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidChangeBackingProperties(_:)" fn window_did_change_backing_properties(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidChangeOcclusionState(_:)" fn window_did_change_occlusion_state(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidChangeScreen(_:)" fn window_did_change_screen(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidChangeScreenProfile(_:)" fn window_did_change_screen_profile(&self, main: MainThread, notification: Notification));
    optional_requirement!("window(_:didDecodeRestorableState:)" fn window_did_decode_restorable_state(&self, main: MainThread, window: NsWindow, state: NsCoder));
    optional_requirement!("windowDidDeminiaturize(_:)" fn window_did_deminiaturize(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidEndLiveResize(_:)" fn window_did_end_live_resize(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidEndSheet(_:)" fn window_did_end_sheet(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidEnterFullScreen(_:)" fn window_did_enter_full_screen(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidEnterVersionBrowser(_:)" fn window_did_enter_version_browser(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidExitFullScreen(_:)" fn window_did_exit_full_screen(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidExitVersionBrowser(_:)" fn window_did_exit_version_browser(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidExpose(_:)" fn window_did_expose(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidFailToEnterFullScreen(_:)" fn window_did_fail_to_enter_full_screen(&self, main: MainThread, window: NsWindow));
    optional_requirement!("windowDidFailToExitFullScreen(_:)" fn window_did_fail_to_exit_full_screen(&self, main: MainThread, window: NsWindow));
    optional_requirement!("windowDidMiniaturize(_:)" fn window_did_miniaturize(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidMove(_:)" fn window_did_move(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidResignKey(_:)" fn window_did_resign_key(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidResignMain(_:)" fn window_did_resign_main(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidResize(_:)" fn window_did_resize(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowDidUpdate(_:)" fn window_did_update(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowForSharingRequest(from:)" fn window_for_sharing_request(&self, main: MainThread, window: NsWindow) -> Option<NsWindow>);
    optional_requirement!("windowShouldClose(_:)" fn window_should_close(&self, main: MainThread, sender: NsWindow) -> bool);
    optional_requirement!("window(_:shouldDragDocumentWith:from:with:)" fn window_should_drag_document_with_from_with(&self, main: MainThread, window: NsWindow, event: NsEvent, drag_image_location: CgPoint, pasteboard: NsPasteboard) -> bool);
    optional_requirement!("window(_:shouldPopUpDocumentPathMenu:)" fn window_should_pop_up_document_path_menu(&self, main: MainThread, window: NsWindow, menu: NsMenu) -> bool);
    optional_requirement!("windowShouldZoom(_:toFrame:)" fn window_should_zoom(&self, main: MainThread, window: NsWindow, new_frame: CgRect) -> bool);
    optional_requirement!("window(_:startCustomAnimationToEnterFullScreenOn:withDuration:)" fn window_start_custom_animation_to_enter_full_screen_on_with_duration(&self, main: MainThread, window: NsWindow, screen: NsScreen, duration: f64));
    optional_requirement!("window(_:startCustomAnimationToEnterFullScreenWithDuration:)" fn window_start_custom_animation_to_enter_full_screen_with_duration(&self, main: MainThread, window: NsWindow, duration: f64));
    optional_requirement!("window(_:startCustomAnimationToExitFullScreenWithDuration:)" fn window_start_custom_animation_to_exit_full_screen_with_duration(&self, main: MainThread, window: NsWindow, duration: f64));
    optional_requirement!("windowWillBeginSheet(_:)" fn window_will_begin_sheet(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowWillClose(_:)" fn window_will_close(&self, main: MainThread, notification: Notification));
    optional_requirement!("window(_:willEncodeRestorableState:)" fn window_will_encode_restorable_state(&self, main: MainThread, window: NsWindow, state: NsCoder));
    optional_requirement!("windowWillEnterFullScreen(_:)" fn window_will_enter_full_screen(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowWillEnterVersionBrowser(_:)" fn window_will_enter_version_browser(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowWillExitFullScreen(_:)" fn window_will_exit_full_screen(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowWillExitVersionBrowser(_:)" fn window_will_exit_version_browser(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowWillMiniaturize(_:)" fn window_will_miniaturize(&self, main: MainThread, notification: Notification));
    optional_requirement!("windowWillMove(_:)" fn window_will_move(&self, main: MainThread, notification: Notification));
    optional_requirement!("window(_:willPositionSheet:using:)" fn window_will_position_sheet_using(&self, main: MainThread, window: NsWindow, sheet: NsWindow, rect: CgRect) -> CgRect);
    optional_requirement!("windowWillResize(_:to:)" fn window_will_resize(&self, main: MainThread, sender: NsWindow, frame_size: CgSize) -> CgSize);
    optional_requirement!("window(_:willResizeForVersionBrowserWithMaxPreferredSize:maxAllowedSize:)" fn window_will_resize_for_version_browser_with_max_preferred_size_max_allowed_size(&self, main: MainThread, window: NsWindow, max_preferred_frame_size: CgSize, max_allowed_frame_size: CgSize) -> CgSize);
    optional_requirement!("windowWillReturnUndoManager(_:)" fn window_will_return_undo_manager(&self, main: MainThread, window: NsWindow) -> Option<UndoManager>);
    optional_requirement!("windowWillStartLiveResize(_:)" fn window_will_start_live_resize(&self, main: MainThread, notification: Notification));
    optional_requirement!("window(_:willUseFullScreenContentSize:)" fn window_will_use_full_screen_content_size(&self, main: MainThread, window: NsWindow, proposed_size: CgSize) -> CgSize);
    optional_requirement!("window(_:willUseFullScreenPresentationOptions:)" fn window_will_use_full_screen_presentation_options(&self, main: MainThread, window: NsWindow, proposed_options: NsApplicationPresentationOptions) -> NsApplicationPresentationOptions);
    optional_requirement!("windowWillUseStandardFrame(_:defaultFrame:)" fn window_will_use_standard_frame(&self, main: MainThread, window: NsWindow, new_frame: CgRect) -> CgRect);
}
