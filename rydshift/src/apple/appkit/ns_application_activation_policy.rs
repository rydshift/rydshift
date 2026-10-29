// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSApplication.ActivationPolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSApplication.ActivationPolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsApplicationActivationPolicy(pub isize);

impl NsApplicationActivationPolicy {
    /// `AppKit.NSApplication.ActivationPolicy.regular`.
    pub const REGULAR: NsApplicationActivationPolicy = NsApplicationActivationPolicy(0);

    /// `AppKit.NSApplication.ActivationPolicy.accessory`.
    pub const ACCESSORY: NsApplicationActivationPolicy = NsApplicationActivationPolicy(1);

    /// `AppKit.NSApplication.ActivationPolicy.prohibited`.
    pub const PROHIBITED: NsApplicationActivationPolicy = NsApplicationActivationPolicy(2);
}

/// `any AppKit.NSApplicationDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSApplicationDelegate")
)]
pub struct AnyNsApplicationDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsApplicationDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsApplicationDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsApplicationDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsApplicationDelegate {
    /// An object that conforms to `AppKit.NSApplicationDelegate` by `value`'s impl of `NsApplicationDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsApplicationDelegate>(main: MainThread, value: T) -> AnyNsApplicationDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSApplicationDelegate`, which a type conforms to through an adapter: `AnyNsApplicationDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSApplicationDelegate")
)]
pub trait NsApplicationDelegate: Sized + 'static {
    optional_requirement!("application(_:delegateHandlesKey:)" fn application_delegate_handles_key(&self, main: MainThread, sender: NsApplication, key: String) -> bool);
    optional_requirement!("applicationDidBecomeActive(_:)" fn application_did_become_active(&self, main: MainThread, notification: Notification));
    optional_requirement!("applicationDidChangeOcclusionState(_:)" fn application_did_change_occlusion_state(&self, main: MainThread, notification: Notification));
    optional_requirement!("applicationDidChangeScreenParameters(_:)" fn application_did_change_screen_parameters(&self, main: MainThread, notification: Notification));
    optional_requirement!("application(_:didDecodeRestorableState:)" fn application_did_decode_restorable_state(&self, main: MainThread, app: NsApplication, coder: NsCoder));
    optional_requirement!("applicationDidFinishLaunching(_:)" fn application_did_finish_launching(&self, main: MainThread, notification: Notification));
    optional_requirement!("applicationDidHide(_:)" fn application_did_hide(&self, main: MainThread, notification: Notification));
    optional_requirement!("application(_:didRegisterForRemoteNotificationsWithDeviceToken:)" fn application_did_register_for_remote_notifications_with_device_token(&self, main: MainThread, application: NsApplication, device_token: Vec<u8>));
    optional_requirement!("applicationDidResignActive(_:)" fn application_did_resign_active(&self, main: MainThread, notification: Notification));
    optional_requirement!("applicationDidUnhide(_:)" fn application_did_unhide(&self, main: MainThread, notification: Notification));
    optional_requirement!("applicationDidUpdate(_:)" fn application_did_update(&self, main: MainThread, notification: Notification));
    optional_requirement!("application(_:didUpdate:)" fn application_did_update_ns_application_ns_user_activity(&self, main: MainThread, application: NsApplication, user_activity: NsUserActivity));
    optional_requirement!("applicationDockMenu(_:)" fn application_dock_menu(&self, main: MainThread, sender: NsApplication) -> Option<NsMenu>);
    optional_requirement!("application(_:open:)" fn application_open(&self, main: MainThread, application: NsApplication, urls: Vec<Url>));
    optional_requirement!("application(_:openFile:)" fn application_open_file(&self, main: MainThread, sender: NsApplication, filename: String) -> bool);
    optional_requirement!("application(_:openFiles:)" fn application_open_files(&self, main: MainThread, sender: NsApplication, filenames: Vec<String>));
    optional_requirement!("application(_:openTempFile:)" fn application_open_temp_file(&self, main: MainThread, sender: NsApplication, filename: String) -> bool);
    optional_requirement!("applicationOpenUntitledFile(_:)" fn application_open_untitled_file(&self, main: MainThread, sender: NsApplication) -> bool);
    optional_requirement!("application(_:printFile:)" fn application_print_file(&self, main: MainThread, sender: NsApplication, filename: String) -> bool);
    optional_requirement!("applicationProtectedDataDidBecomeAvailable(_:)" fn application_protected_data_did_become_available(&self, main: MainThread, notification: Notification));
    optional_requirement!("applicationProtectedDataWillBecomeUnavailable(_:)" fn application_protected_data_will_become_unavailable(&self, main: MainThread, notification: Notification));
    optional_requirement!("applicationShouldAutomaticallyLocalizeKeyEquivalents(_:)" fn application_should_automatically_localize_key_equivalents(&self, main: MainThread, application: NsApplication) -> bool);
    optional_requirement!("applicationShouldHandleReopen(_:hasVisibleWindows:)" fn application_should_handle_reopen(&self, main: MainThread, sender: NsApplication, has_visible_windows: bool) -> bool);
    optional_requirement!("applicationShouldOpenUntitledFile(_:)" fn application_should_open_untitled_file(&self, main: MainThread, sender: NsApplication) -> bool);
    optional_requirement!("applicationShouldTerminate(_:)" fn application_should_terminate(&self, main: MainThread, sender: NsApplication) -> NsApplicationTerminateReply);
    optional_requirement!("applicationShouldTerminateAfterLastWindowClosed(_:)" fn application_should_terminate_after_last_window_closed(&self, main: MainThread, sender: NsApplication) -> bool);
    optional_requirement!("applicationSupportsSecureRestorableState(_:)" fn application_supports_secure_restorable_state(&self, main: MainThread, app: NsApplication) -> bool);
    optional_requirement!("applicationWillBecomeActive(_:)" fn application_will_become_active(&self, main: MainThread, notification: Notification));
    optional_requirement!("application(_:willContinueUserActivityWithType:)" fn application_will_continue_user_activity_with_type(&self, main: MainThread, application: NsApplication, user_activity_type: String) -> bool);
    optional_requirement!("application(_:willEncodeRestorableState:)" fn application_will_encode_restorable_state(&self, main: MainThread, app: NsApplication, coder: NsCoder));
    optional_requirement!("applicationWillFinishLaunching(_:)" fn application_will_finish_launching(&self, main: MainThread, notification: Notification));
    optional_requirement!("applicationWillHide(_:)" fn application_will_hide(&self, main: MainThread, notification: Notification));
    optional_requirement!("applicationWillResignActive(_:)" fn application_will_resign_active(&self, main: MainThread, notification: Notification));
    optional_requirement!("applicationWillTerminate(_:)" fn application_will_terminate(&self, main: MainThread, notification: Notification));
    optional_requirement!("applicationWillUnhide(_:)" fn application_will_unhide(&self, main: MainThread, notification: Notification));
    optional_requirement!("applicationWillUpdate(_:)" fn application_will_update(&self, main: MainThread, notification: Notification));
}
