// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.Scene`, which a type conforms to itself.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "SwiftUI.Scene"))]
pub trait Scene: Sized {
    /// `SwiftUI.Scene.body`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "body", property))]
    fn body(&self, main: MainThread) -> impl Scene;

    /// `SwiftUI.Scene.restorationBehavior(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "restorationBehavior(_:)"))]
    fn restoration_behavior(
        self,
        platform: Platform,
        behavior: &SceneRestorationBehavior,
    ) -> SomeScene {
        let _ = behavior;
        platform.never()
    }

    /// `SwiftUI.Scene.windowResizability(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "windowResizability(_:)"))]
    fn window_resizability(
        self,
        platform: Platform,
        resizability: &WindowResizability,
    ) -> SomeScene {
        let _ = resizability;
        platform.never()
    }

    /// `SwiftUI.Scene.windowLevel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "windowLevel(_:)", available = "macOS 15.0")
    )]
    fn window_level(self, platform: Platform, level: &WindowLevel) -> SomeScene {
        let _ = level;
        platform.never()
    }

    /// `SwiftUI.Scene.dialogIcon(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dialogIcon(_:)", available = "macOS 15.0")
    )]
    fn dialog_icon(self, platform: Platform, icon: Option<&Image>) -> SomeScene {
        let _ = icon;
        platform.never()
    }

    /// `SwiftUI.Scene.windowBackgroundDragBehavior(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "windowBackgroundDragBehavior(_:)",
            available = "macOS 15.0"
        )
    )]
    fn window_background_drag_behavior(
        self,
        platform: Platform,
        behavior: &WindowInteractionBehavior,
    ) -> SomeScene {
        let _ = behavior;
        platform.never()
    }

    /// `SwiftUI.Scene.windowManagerRole(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "windowManagerRole(_:)"))]
    fn window_manager_role(self, platform: Platform, role: &WindowManagerRole) -> SomeScene {
        let _ = role;
        platform.never()
    }

    /// `SwiftUI.Scene.defaultPosition(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "defaultPosition(_:)", available = "macOS 15.0")
    )]
    fn default_position(self, platform: Platform, position: &UnitPoint) -> SomeScene {
        let _ = position;
        platform.never()
    }

    /// `SwiftUI.Scene.defaultSize(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "defaultSize(_:)"))]
    fn default_size(self, platform: Platform, size: CgSize) -> SomeScene {
        let _ = size;
        platform.never()
    }

    /// `SwiftUI.Scene.defaultSize(width:height:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "defaultSize(width:height:)"))]
    fn default_size_width_height(self, platform: Platform, width: f64, height: f64) -> SomeScene {
        let _ = (width, height);
        platform.never()
    }

    /// `SwiftUI.Scene.dialogSuppressionToggle(_:isSuppressed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "dialogSuppressionToggle(_:isSuppressed:)",
            available = "macOS 15.0"
        )
    )]
    fn dialog_suppression_toggle_is_suppressed_localized_string_key_binding_bool(
        self,
        platform: Platform,
        title_key: &LocalizedStringKey,
        is_suppressed: &Binding<bool>,
    ) -> SomeScene {
        let _ = (title_key, is_suppressed);
        platform.never()
    }

    /// `SwiftUI.Scene.dialogSuppressionToggle(_:isSuppressed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "dialogSuppressionToggle(_:isSuppressed:)",
            available = "macOS 15.0"
        )
    )]
    fn dialog_suppression_toggle_is_suppressed_localized_string_resource_binding_bool(
        self,
        platform: Platform,
        title_resource: &LocalizedStringResource,
        is_suppressed: &Binding<bool>,
    ) -> SomeScene {
        let _ = (title_resource, is_suppressed);
        platform.never()
    }

    /// `SwiftUI.Scene.dialogSuppressionToggle(_:isSuppressed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "dialogSuppressionToggle(_:isSuppressed:)",
            available = "macOS 15.0"
        )
    )]
    fn dialog_suppression_toggle_is_suppressed_text_binding_bool(
        self,
        platform: Platform,
        label: &Text,
        is_suppressed: &Binding<bool>,
    ) -> SomeScene {
        let _ = (label, is_suppressed);
        platform.never()
    }

    /// `SwiftUI.Scene.dialogSuppressionToggle(isSuppressed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "dialogSuppressionToggle(isSuppressed:)",
            available = "macOS 15.0"
        )
    )]
    fn dialog_suppression_toggle_is_suppressed_binding_bool(
        self,
        platform: Platform,
        is_suppressed: &Binding<bool>,
    ) -> SomeScene {
        let _ = is_suppressed;
        platform.never()
    }

    /// `SwiftUI.Scene.defaultAppStorage(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "defaultAppStorage(_:)"))]
    fn default_app_storage(self, platform: Platform, store: &UserDefaults) -> SomeScene {
        let _ = store;
        platform.never()
    }

    /// `SwiftUI.Scene.defaultLaunchBehavior(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "defaultLaunchBehavior(_:)", available = "macOS 15.0")
    )]
    fn default_launch_behavior(
        self,
        platform: Platform,
        behavior: &SceneLaunchBehavior,
    ) -> SomeScene {
        let _ = behavior;
        platform.never()
    }

    /// `SwiftUI.Scene.windowIdealSize(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "windowIdealSize(_:)", available = "macOS 15.0")
    )]
    fn window_ideal_size(self, platform: Platform, ideal_size: &WindowIdealSize) -> SomeScene {
        let _ = ideal_size;
        platform.never()
    }

    /// `SwiftUI.Scene.persistentSystemOverlays(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "persistentSystemOverlays(_:)")
    )]
    fn persistent_system_overlays(
        self,
        platform: Platform,
        preferred_visibility: Visibility,
    ) -> SomeScene {
        let _ = preferred_visibility;
        platform.never()
    }

    /// `SwiftUI.Scene.dialogSeverity(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "dialogSeverity(_:)", available = "macOS 15.0")
    )]
    fn dialog_severity(self, platform: Platform, severity: &DialogSeverity) -> SomeScene {
        let _ = severity;
        platform.never()
    }

    /// `SwiftUI.Scene.commandsRemoved()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "commandsRemoved()"))]
    fn commands_removed(self, platform: Platform) -> SomeScene {
        platform.never()
    }

    /// `SwiftUI.Scene.keyboardShortcut(_:modifiers:localization:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "keyboardShortcut(_:modifiers:localization:)",
            available = "macOS 15.0"
        )
    )]
    fn keyboard_shortcut_modifiers_localization(
        self,
        platform: Platform,
        key: &KeyEquivalent,
        modifiers: &EventModifiers,
        localization: &KeyboardShortcutLocalization,
    ) -> SomeScene {
        let _ = (key, modifiers, localization);
        platform.never()
    }

    /// `SwiftUI.Scene.keyboardShortcut(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "keyboardShortcut(_:)", available = "macOS 15.0")
    )]
    fn keyboard_shortcut(
        self,
        platform: Platform,
        shortcut: Option<&KeyboardShortcut>,
    ) -> SomeScene {
        let _ = shortcut;
        platform.never()
    }

    /// `SwiftUI.Scene.windowToolbarLabelStyle(fixed:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "windowToolbarLabelStyle(fixed:)")
    )]
    fn window_toolbar_label_style_fixed(
        self,
        platform: Platform,
        fixed: &ToolbarLabelStyle,
    ) -> SomeScene {
        let _ = fixed;
        platform.never()
    }

    /// `SwiftUI.Scene.windowToolbarLabelStyle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "windowToolbarLabelStyle(_:)"))]
    fn window_toolbar_label_style(
        self,
        platform: Platform,
        toolbar_label_style: &Binding<ToolbarLabelStyle>,
    ) -> SomeScene {
        let _ = toolbar_label_style;
        platform.never()
    }
}

/// `some SwiftUI.Scene`: a value only Swift knows the type of.
#[cfg_attr(rydshift, rydshift_tool::apple(opaque = "SwiftUI.Scene"))]
pub struct SomeScene {
    absent: Absent,
}

/// The platform's own conformance of `some SwiftUI.Scene` to `SwiftUI.Scene`.
impl Scene for SomeScene {
    fn body(&self, main: MainThread) -> impl Scene {
        let _ = self.absent;
        main.never::<SomeScene>()
    }
}
