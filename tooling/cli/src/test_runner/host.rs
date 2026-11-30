//! What this machine can run of a platform's code: the web's on any host, as Deno and the
//! browsers run there, and Apple's only on a Mac, the one host whose Swift builds
//! `RydshiftApple` and that drives an app.

use rydshift_ir::host::HostPlatform;

/// Whether this host runs what calls `platform`'s bindings.
pub(super) const fn runs(platform: HostPlatform) -> bool {
    match platform {
        HostPlatform::Web => true,
        HostPlatform::Apple => cfg!(target_os = "macos"),
    }
}

/// The host that runs what calls `platform`'s bindings, for a run that says why it did not.
pub(super) const fn needed(platform: HostPlatform) -> &'static str {
    match platform {
        HostPlatform::Web => "any host",
        HostPlatform::Apple => "macOS",
    }
}
