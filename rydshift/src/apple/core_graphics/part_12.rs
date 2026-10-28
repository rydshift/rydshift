// CoreGraphics: its geometry, which CoreFoundation declares, and its own types.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CgEvent {
    /// `CoreGraphics.CGEvent.init(source:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(source:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_source(platform: Platform, source: Option<&CgEventSource>) -> Option<CgEvent> {
        let _ = source;
        platform.never()
    }

    /// `CoreGraphics.CGEvent.init(keyboardEventSource:virtualKey:keyDown:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(keyboardEventSource:virtualKey:keyDown:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_keyboard_event_source_virtual_key_key_down(
        platform: Platform,
        source: Option<&CgEventSource>,
        virtual_key: u16,
        key_down: bool,
    ) -> Option<CgEvent> {
        let _ = (source, virtual_key, key_down);
        platform.never()
    }

    /// `CoreGraphics.CGEvent.copy()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "copy()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn copy(&self) -> Option<CgEvent> {
        match self.absent {}
    }

    /// `CoreGraphics.CGEvent.setSource(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setSource(_:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn set_source(&self, source: Option<&CgEventSource>) {
        let _ = source;
        match self.absent {}
    }

    /// `CoreGraphics.CGEvent.timestamp`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "timestamp", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn timestamp(&self) -> u64 {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGEvent.timestamp`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "timestamp",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_timestamp(&self, value: u64) {
        let _ = value;
        match self.absent {}
    }

    /// `CoreGraphics.CGEvent.location`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "location", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn location(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `CoreGraphics.CGEvent.location`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "location",
            set,
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn set_location(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `CoreGraphics.CGEvent.unflippedLocation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "unflippedLocation",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn unflipped_location(&self) -> CgPoint {
        match self.absent {}
    }
}

/// `CoreGraphics.CGEventSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "CoreGraphics.CGEventSource",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct CgEventSource {
    pub(crate) absent: Absent,
}

impl Clone for CgEventSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CgEventSource {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &CgEventSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}
