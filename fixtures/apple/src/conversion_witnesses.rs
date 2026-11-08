fn converted<Source, Target: From<Source>>(value: Source) -> Target {
    Target::from(value)
}

fn converted_fallibly<Source, Target: TryFrom<Source>>(
    value: Source,
) -> Result<Target, Target::Error> {
    Target::try_from(value)
}

pub fn main() {
    let boxed: Box<[u8]> = converted([3_u8, 4, 5]);
    println!("{boxed:?}");
    let valid: Result<String, _> = converted_fallibly(vec![111_u8, 107]);
    let valid = matches!(valid, Ok(text) if text == "ok");
    let invalid: Result<String, _> = converted_fallibly(vec![0xff_u8]);
    println!("{valid} {}", invalid.is_err());
}
