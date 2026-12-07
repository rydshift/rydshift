//! What the target the crate is compiled for decides about the standard library's behavior.

use rustc_middle::ty::TyCtxt;
use rustc_span::Symbol;
use rydshift_ir::TableGroup;

/// The group hashbrown's tables read on the target, chosen by the configuration its `cfg_if!`
/// reads: SSE2 on x86, NEON on little-endian AArch64, LSX on LoongArch, the generic one
/// otherwise, over a 64-bit word where the target has one.
pub(in crate::resolve) fn table_group(tcx: TyCtxt<'_>) -> TableGroup {
    let configured = |name: &str, value: &str| {
        tcx.sess
            .config
            .contains(&(Symbol::intern(name), Some(Symbol::intern(value))))
    };
    let arch = |value: &str| configured("target_arch", value);
    let feature = |value: &str| configured("target_feature", value);
    if feature("sse2") && (arch("x86") || arch("x86_64")) {
        TableGroup::Wide
    } else if arch("aarch64") && feature("neon") && configured("target_endian", "little") {
        TableGroup::Neon
    } else if arch("loongarch64") && feature("lsx") {
        TableGroup::Wide
    } else if configured("target_pointer_width", "64")
        || arch("aarch64")
        || arch("x86_64")
        || arch("wasm32")
    {
        TableGroup::Generic
    } else {
        TableGroup::GenericNarrow
    }
}
