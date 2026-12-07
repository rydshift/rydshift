use super::super::rooted::{extern_crate_of, extern_root, rooted, standard_names};

#[test]
fn another_crate_is_reached_through_a_name_at_the_root() {
    assert_eq!(extern_root("anstyle"), "crate::__rydshift_extern_anstyle");
    assert_eq!(
        rooted("core::fmt::Debug"),
        "crate::__rydshift_extern_core::fmt::Debug"
    );
    assert_eq!(
        extern_crate_of("crate::__rydshift_extern_anstyle::Style<u8>"),
        Some("anstyle")
    );
    assert_eq!(extern_crate_of("crate::__rydshift_extern_"), None);
    assert_eq!(extern_crate_of("crate::module::Style"), None);
    assert_eq!(extern_crate_of("::anstyle::Style"), None);
}

#[test]
fn the_root_declares_the_standard_library_and_each_crate_the_written_code_names() {
    let standard = "#[doc(hidden)] extern crate core as __rydshift_extern_core; #[doc(hidden)] extern crate std as __rydshift_extern_std;";
    assert_eq!(standard_names([]), standard);
    assert_eq!(
        standard_names([
            "impl crate::__rydshift_extern_syn::Thing for crate::__rydshift_extern_anstyle::Style {}",
            "fn read() -> crate::__rydshift_extern_core::option::Option<crate::__rydshift_extern_syn::Ident> {}",
        ]),
        "#[doc(hidden)] extern crate anstyle as __rydshift_extern_anstyle; #[doc(hidden)] extern crate core as __rydshift_extern_core; #[doc(hidden)] extern crate std as __rydshift_extern_std; #[doc(hidden)] extern crate syn as __rydshift_extern_syn;"
    );
}
