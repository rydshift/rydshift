// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Stream {
    /// `Foundation.Stream.open()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "open()"))]
    pub fn open(&self) {
        match self.absent {}
    }

    /// `Foundation.Stream.close()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "close()"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `Foundation.Stream.streamStatus`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "streamStatus"))]
    pub fn stream_status(&self) -> StreamStatus {
        match self.absent {}
    }

    /// `Foundation.Stream.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> Stream {
        platform.never()
    }
}

/// `Foundation.Stream.Event`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.Stream.Event", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StreamEvent(pub usize);

impl StreamEvent {
    /// `Foundation.Stream.Event.openCompleted`.
    pub const OPEN_COMPLETED: StreamEvent = StreamEvent(1);

    /// `Foundation.Stream.Event.hasBytesAvailable`.
    pub const HAS_BYTES_AVAILABLE: StreamEvent = StreamEvent(2);

    /// `Foundation.Stream.Event.hasSpaceAvailable`.
    pub const HAS_SPACE_AVAILABLE: StreamEvent = StreamEvent(4);

    /// `Foundation.Stream.Event.errorOccurred`.
    pub const ERROR_OCCURRED: StreamEvent = StreamEvent(8);

    /// `Foundation.Stream.Event.endEncountered`.
    pub const END_ENCOUNTERED: StreamEvent = StreamEvent(16);
}

impl std::ops::BitOr for StreamEvent {
    type Output = StreamEvent;

    fn bitor(self, other: StreamEvent) -> StreamEvent {
        StreamEvent(self.0 | other.0)
    }
}

/// `Foundation.Stream.Status`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.Stream.Status"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StreamStatus(pub usize);

impl StreamStatus {
    /// `Foundation.Stream.Status.notOpen`.
    pub const NOT_OPEN: StreamStatus = StreamStatus(0);

    /// `Foundation.Stream.Status.opening`.
    pub const OPENING: StreamStatus = StreamStatus(1);

    /// `Foundation.Stream.Status.open`.
    pub const OPEN: StreamStatus = StreamStatus(2);

    /// `Foundation.Stream.Status.reading`.
    pub const READING: StreamStatus = StreamStatus(3);

    /// `Foundation.Stream.Status.writing`.
    pub const WRITING: StreamStatus = StreamStatus(4);

    /// `Foundation.Stream.Status.atEnd`.
    pub const AT_END: StreamStatus = StreamStatus(5);

    /// `Foundation.Stream.Status.closed`.
    pub const CLOSED: StreamStatus = StreamStatus(6);

    /// `Foundation.Stream.Status.error`.
    pub const ERROR: StreamStatus = StreamStatus(7);
}

/// `Foundation.StringStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.StringStyle"))]
pub struct StringStyle {
    absent: Absent,
}

impl Clone for StringStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StringStyle {
    /// `Foundation.StringStyle.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &str) -> String {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.StringStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.TermOfAddress`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.TermOfAddress"))]
pub struct TermOfAddress {
    absent: Absent,
}

impl Clone for TermOfAddress {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TermOfAddress {
    /// `Foundation.TermOfAddress.language`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "language"))]
    pub fn language(&self) -> Option<LocaleLanguage> {
        match self.absent {}
    }

    /// `Foundation.TermOfAddress.pronouns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pronouns"))]
    pub fn pronouns(&self) -> Vec<MorphologyPronoun> {
        match self.absent {}
    }

    /// `Foundation.TermOfAddress.neutral`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "neutral"))]
    pub fn neutral(platform: Platform) -> TermOfAddress {
        platform.never()
    }

    /// `Foundation.TermOfAddress.feminine`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "feminine"))]
    pub fn feminine(platform: Platform) -> TermOfAddress {
        platform.never()
    }

    /// `Foundation.TermOfAddress.masculine`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "masculine"))]
    pub fn masculine(platform: Platform) -> TermOfAddress {
        platform.never()
    }

    /// `Foundation.TermOfAddress.currentUser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "currentUser"))]
    pub fn current_user(platform: Platform) -> TermOfAddress {
        platform.never()
    }

    /// `Foundation.TermOfAddress.localized(language:pronouns:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "localized(language:pronouns:)")
    )]
    pub fn localized(
        platform: Platform,
        language: &LocaleLanguage,
        pronouns: &[&MorphologyPronoun],
    ) -> TermOfAddress {
        let _ = (language, pronouns);
        platform.never()
    }

    /// `Foundation.TermOfAddress.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}
