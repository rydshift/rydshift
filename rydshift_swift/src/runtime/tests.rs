use super::Runtime;

/// The runtime tells a panic's `&str` and `String` payloads apart by the identities it
/// declares for those types, which the back end hands the program's `Any` of each.
#[test]
fn the_runtime_declares_the_payload_identities_the_back_end_names() {
    let panics = include_str!("../../../mirror/swift/Sources/RydshiftMirror/lang/Panic.swift");
    for identity in [Runtime::StaticStrIdentity, Runtime::StringIdentity] {
        let declared = format!("public enum {}: TypeIdentity", identity.as_str());
        assert!(
            panics.contains(&declared),
            "`{declared}` is not in Panic.swift"
        );
    }
}
