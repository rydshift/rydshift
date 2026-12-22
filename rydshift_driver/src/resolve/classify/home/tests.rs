use super::rebased;

#[test]
fn a_path_is_named_one_module_further_in() {
    for (written, named) in [
        ("Counter", "Counter"),
        (" shapes::Circle ", "shapes::Circle"),
        ("crate::a::B", "crate::a::B"),
        ("self::Meter", "super::Meter"),
        ("super::Meter", "super::super::Meter"),
        ("super::super::a::Meter", "super::super::super::a::Meter"),
        ("From<u32>", "From<u32>"),
        ("Parser<'a>", "Parser<'_>"),
        ("Pair<'static, 'long_name, u8>", "Pair<'static, '_, u8>"),
        ("From<self::Meters>", "From<super::Meters>"),
        (
            "Wrapper<super::Inner, self :: a::self_made>",
            "Wrapper<super::super::Inner, super :: a::self_made>",
        ),
        ("Key<'x', 'a, '\\''>", "Key<'x', '_, '\\''>"),
    ] {
        assert_eq!(rebased(written), named);
    }
}
