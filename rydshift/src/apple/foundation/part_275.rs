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

    /// `Foundation.Stream.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyStreamDelegate> {
        match self.absent {}
    }

    /// Sets `Foundation.Stream.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyStreamDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Stream.setProperty(_:forKey:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setProperty(_:forKey:)"))]
    pub fn set_property(&self, property: Option<&NsObject>, key: &StreamPropertyKey) -> bool {
        let _ = (property, key);
        match self.absent {}
    }

    /// `Foundation.Stream.schedule(in:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "schedule(in:forMode:)"))]
    pub fn schedule(&self, a_run_loop: &RunLoop, mode: &RunLoopMode) {
        let _ = (a_run_loop, mode);
        match self.absent {}
    }

    /// `Foundation.Stream.remove(from:forMode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(from:forMode:)"))]
    pub fn remove(&self, a_run_loop: &RunLoop, mode: &RunLoopMode) {
        let _ = (a_run_loop, mode);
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

/// `any Foundation.StreamDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "Foundation.StreamDelegate"))]
pub struct AnyStreamDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyStreamDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyStreamDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyStreamDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyStreamDelegate {
    /// An object that conforms to `Foundation.StreamDelegate` by `value`'s impl of `StreamDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: StreamDelegate>(main: MainThread, value: T) -> AnyStreamDelegate {
        let _ = value;
        main.never()
    }
}

/// `Foundation.StreamDelegate`, which a type conforms to through an adapter: `AnyStreamDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "Foundation.StreamDelegate"))]
pub trait StreamDelegate: Sized + 'static {}

/// `Foundation.Stream.Event`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.Stream.Event", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct StreamEvent(pub usize);

impl std::ops::BitOr for StreamEvent {
    type Output = StreamEvent;

    fn bitor(self, other: StreamEvent) -> StreamEvent {
        StreamEvent(self.0 | other.0)
    }
}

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

/// `Foundation.StreamNetworkServiceTypeValue`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.StreamNetworkServiceTypeValue")
)]
pub struct StreamNetworkServiceTypeValue {
    pub(crate) absent: Absent,
}

impl Clone for StreamNetworkServiceTypeValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StreamNetworkServiceTypeValue {
    /// `Foundation.StreamNetworkServiceTypeValue.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> StreamNetworkServiceTypeValue {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.StreamNetworkServiceTypeValue.voIP`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "voIP"))]
    pub fn vo_ip(platform: Platform) -> StreamNetworkServiceTypeValue {
        platform.never()
    }

    /// `Foundation.StreamNetworkServiceTypeValue.video`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "video"))]
    pub fn video(platform: Platform) -> StreamNetworkServiceTypeValue {
        platform.never()
    }

    /// `Foundation.StreamNetworkServiceTypeValue.background`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "background"))]
    pub fn background(platform: Platform) -> StreamNetworkServiceTypeValue {
        platform.never()
    }

    /// `Foundation.StreamNetworkServiceTypeValue.voice`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "voice"))]
    pub fn voice(platform: Platform) -> StreamNetworkServiceTypeValue {
        platform.never()
    }

    /// `Foundation.StreamNetworkServiceTypeValue.callSignaling`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "callSignaling"))]
    pub fn call_signaling(platform: Platform) -> StreamNetworkServiceTypeValue {
        platform.never()
    }
}

/// `Foundation.Stream.PropertyKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Stream.PropertyKey")
)]
pub struct StreamPropertyKey {
    pub(crate) absent: Absent,
}

impl Clone for StreamPropertyKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
