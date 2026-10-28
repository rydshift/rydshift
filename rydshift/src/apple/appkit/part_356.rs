// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsSliderTouchBarItem {
    /// `AppKit.NSSliderTouchBarItem.minimumValueAccessory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumValueAccessory"))]
    pub fn minimum_value_accessory(&self) -> Option<NsSliderAccessory> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderTouchBarItem.minimumValueAccessory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumValueAccessory", set)
    )]
    pub fn set_minimum_value_accessory(&self, value: Option<&NsSliderAccessory>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderTouchBarItem.maximumValueAccessory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumValueAccessory"))]
    pub fn maximum_value_accessory(&self) -> Option<NsSliderAccessory> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderTouchBarItem.maximumValueAccessory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumValueAccessory", set)
    )]
    pub fn set_maximum_value_accessory(&self, value: Option<&NsSliderAccessory>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderTouchBarItem.valueAccessoryWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "valueAccessoryWidth"))]
    pub fn value_accessory_width(&self) -> NsSliderAccessoryWidth {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderTouchBarItem.valueAccessoryWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "valueAccessoryWidth", set))]
    pub fn set_value_accessory_width(&self, value: &NsSliderAccessoryWidth) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel"))]
    pub fn customization_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSliderTouchBarItem.customizationLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationLabel", set))]
    pub fn set_customization_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSliderTouchBarItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(
        main: MainThread,
        identifier: &NsTouchBarItemIdentifier,
    ) -> NsSliderTouchBarItem {
        let _ = identifier;
        main.never()
    }

    /// `AppKit.NSSliderTouchBarItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsSliderTouchBarItem> {
        let _ = coder;
        main.never()
    }
}

/// `AppKit.NSSound`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSSound"))]
pub struct NsSound {
    pub(crate) absent: Absent,
}

impl Clone for NsSound {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSound {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSound> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSound) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSound {
    /// `AppKit.NSSound.beep()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "beep()"))]
    pub fn beep(platform: Platform) {
        platform.never()
    }

    /// `AppKit.NSSound.init(contentsOf:byReference:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOf:byReference:)"))]
    pub fn with_contents_of_by_reference(
        platform: Platform,
        url: &Url,
        by_ref: bool,
    ) -> Option<NsSound> {
        let _ = (url, by_ref);
        platform.never()
    }

    /// `AppKit.NSSound.init(contentsOfFile:byReference:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOfFile:byReference:)")
    )]
    pub fn with_contents_of_file_by_reference(
        platform: Platform,
        path: &str,
        by_ref: bool,
    ) -> Option<NsSound> {
        let _ = (path, by_ref);
        platform.never()
    }

    /// `AppKit.NSSound.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, data: &[u8]) -> Option<NsSound> {
        let _ = data;
        platform.never()
    }

    /// `AppKit.NSSound.canInit(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "canInit(with:)"))]
    pub fn can_init(platform: Platform, pasteboard: &NsPasteboard) -> bool {
        let _ = pasteboard;
        platform.never()
    }

    /// `AppKit.NSSound.soundUnfilteredTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "soundUnfilteredTypes")
    )]
    pub fn sound_unfiltered_types(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `AppKit.NSSound.init(pasteboard:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(pasteboard:)"))]
    pub fn with_pasteboard(platform: Platform, pasteboard: &NsPasteboard) -> Option<NsSound> {
        let _ = pasteboard;
        platform.never()
    }

    /// `AppKit.NSSound.write(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(to:)"))]
    pub fn write(&self, pasteboard: &NsPasteboard) {
        let _ = pasteboard;
        match self.absent {}
    }

    /// `AppKit.NSSound.play()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "play()"))]
    pub fn play(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSSound.pause()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pause()"))]
    pub fn pause(&self) -> bool {
        match self.absent {}
    }
}
