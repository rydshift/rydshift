// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDevice {
    /// `UIKit.UIDevice.playInputClick()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "playInputClick()"))]
    pub fn play_input_click(&self) {
        match self.absent {}
    }

    /// `UIKit.UIDevice.orientationDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "orientationDidChangeNotification", nonisolated)
    )]
    pub fn orientation_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIDevice.batteryStateDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "batteryStateDidChangeNotification", nonisolated)
    )]
    pub fn battery_state_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIDevice.batteryLevelDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "batteryLevelDidChangeNotification", nonisolated)
    )]
    pub fn battery_level_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIDevice.proximityStateDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "proximityStateDidChangeNotification", nonisolated)
    )]
    pub fn proximity_state_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UIDevice.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDevice {
        main.never()
    }
}

/// `UIKit.UIDevice.BatteryState`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIDevice.BatteryState"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiDeviceBatteryState(pub isize);

impl UiDeviceBatteryState {
    /// `UIKit.UIDevice.BatteryState.unknown`.
    pub const UNKNOWN: UiDeviceBatteryState = UiDeviceBatteryState(0);

    /// `UIKit.UIDevice.BatteryState.unplugged`.
    pub const UNPLUGGED: UiDeviceBatteryState = UiDeviceBatteryState(1);

    /// `UIKit.UIDevice.BatteryState.charging`.
    pub const CHARGING: UiDeviceBatteryState = UiDeviceBatteryState(2);

    /// `UIKit.UIDevice.BatteryState.full`.
    pub const FULL: UiDeviceBatteryState = UiDeviceBatteryState(3);
}

/// `UIKit.UIDeviceOrientation`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIDeviceOrientation"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiDeviceOrientation(pub isize);

impl UiDeviceOrientation {
    /// `UIKit.UIDeviceOrientation.unknown`.
    pub const UNKNOWN: UiDeviceOrientation = UiDeviceOrientation(0);

    /// `UIKit.UIDeviceOrientation.portrait`.
    pub const PORTRAIT: UiDeviceOrientation = UiDeviceOrientation(1);

    /// `UIKit.UIDeviceOrientation.portraitUpsideDown`.
    pub const PORTRAIT_UPSIDE_DOWN: UiDeviceOrientation = UiDeviceOrientation(2);

    /// `UIKit.UIDeviceOrientation.landscapeLeft`.
    pub const LANDSCAPE_LEFT: UiDeviceOrientation = UiDeviceOrientation(3);

    /// `UIKit.UIDeviceOrientation.landscapeRight`.
    pub const LANDSCAPE_RIGHT: UiDeviceOrientation = UiDeviceOrientation(4);

    /// `UIKit.UIDeviceOrientation.faceUp`.
    pub const FACE_UP: UiDeviceOrientation = UiDeviceOrientation(5);

    /// `UIKit.UIDeviceOrientation.faceDown`.
    pub const FACE_DOWN: UiDeviceOrientation = UiDeviceOrientation(6);
}

/// `UIKit.UIDictationPhrase`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDictationPhrase", main_actor)
)]
pub struct UiDictationPhrase {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDictationPhrase {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDictationPhrase {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDictationPhrase`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDictationPhrase> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDictationPhrase) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDictationPhrase {
    /// `UIKit.UIDictationPhrase.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text"))]
    pub fn text(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIDictationPhrase.alternativeInterpretations`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "alternativeInterpretations")
    )]
    pub fn alternative_interpretations(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `UIKit.UIDictationPhrase.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDictationPhrase {
        main.never()
    }
}

/// `UIKit.UIDisplayGamut`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIDisplayGamut"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiDisplayGamut(pub isize);

impl UiDisplayGamut {
    /// `UIKit.UIDisplayGamut.unspecified`.
    pub const UNSPECIFIED: UiDisplayGamut = UiDisplayGamut(-1);

    /// `UIKit.UIDisplayGamut.SRGB`.
    pub const SRGB: UiDisplayGamut = UiDisplayGamut(0);

    /// `UIKit.UIDisplayGamut.P3`.
    pub const P_3: UiDisplayGamut = UiDisplayGamut(1);
}

/// `UIKit.UIDocument`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIDocument"))]
pub struct UiDocument {
    pub(crate) absent: Absent,
}

impl Clone for UiDocument {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiDocument {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDocument> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDocument) -> bool {
        let _ = other;
        match self.absent {}
    }
}
