// What `remote-playback` defines and adds to the platform's interfaces.
//
// Written by `tooling/browser/` from webref's WebIDL: `pixi run generate:browser` writes it
// again; never edit it.

/// The enumeration `RemotePlaybackState`.
#[cfg_attr(rydshift, rydshift::web(enumeration))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RemotePlaybackState {
    #[cfg_attr(rydshift, rydshift::web(value = "connecting"))]
    Connecting,
    #[cfg_attr(rydshift, rydshift::web(value = "connected"))]
    Connected,
    #[cfg_attr(rydshift, rydshift::web(value = "disconnected"))]
    Disconnected,
}
