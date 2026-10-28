// What `remote-playback` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

impl RemotePlayback {
    /// `RemotePlayback.prompt`.
    /// Shipped by Blink, WebKit, not by every engine (browser-compat-data `api.RemotePlayback.prompt`).
    #[cfg_attr(rydshift, rydshift_tool::web(method = "prompt", throws, promise))]
    pub fn prompt(&self) -> Promised<Result<(), RemotePlaybackPromptError>> {
        match self.absent {}
    }
}

/// The enumeration `RemotePlaybackState`.
#[cfg_attr(rydshift, rydshift_tool::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RemotePlaybackState {
    #[cfg_attr(rydshift, rydshift_tool::web(value = "connecting"))]
    Connecting,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "connected"))]
    Connected,
    #[cfg_attr(rydshift, rydshift_tool::web(value = "disconnected"))]
    Disconnected,
}
