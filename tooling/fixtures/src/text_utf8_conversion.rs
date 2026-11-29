//! Bytes become text exactly where they are UTF-8, a leading byte order mark included, and the
//! errors say where they stop being.

fn describe(bytes: &[u8]) {
    match std::str::from_utf8(bytes) {
        Ok(text) => println!("{bytes:?}: ok {text:?} {}", text.len()),
        Err(error) => println!(
            "{bytes:?}: {error} (valid up to {}, length {:?}) {error:?}",
            error.valid_up_to(),
            error.error_len()
        ),
    }
}

pub fn main() {
    let cases: [&[u8]; 14] = [
        b"",
        b"plain",
        &[0xEF, 0xBB, 0xBF, b'a'],
        &[0xC3, 0xA9],
        &[0xE2, 0x82, 0xAC],
        &[0xF0, 0x9F, 0x98, 0x80],
        &[b'a', 0x80],
        &[b'a', 0xC3],
        &[0xE2, 0x82],
        &[0xE2, 0x41],
        &[0xE2, 0x82, 0x41],
        &[0xED, 0xA0, 0x80],
        &[0xF4, 0x90, 0x80, 0x80],
        &[0xC0, 0xAF],
    ];
    for bytes in cases {
        describe(bytes);
    }
    let owned = String::from_utf8(vec![0xEF, 0xBB, 0xBF, b'h', b'i']);
    match owned {
        Ok(text) => println!("owned {text:?} {}", text.chars().count()),
        Err(error) => println!("owned failed {error}"),
    }
    match String::from_utf8(vec![b'o', b'k', 0xFF, b'!']) {
        Ok(text) => println!("unexpected {text}"),
        Err(error) => {
            println!("{error} / {:?}", error.utf8_error());
            println!("{error:?}");
            let bytes = error.into_bytes();
            println!("given back {bytes:?}");
        }
    }
    let lossy = String::from_utf8_lossy(&[b'a', 0xFF, b'b', 0xE2, 0x82]);
    println!("lossy {lossy:?} {}", lossy.len());
    let clean = String::from_utf8_lossy(b"clean");
    println!("clean {clean}");
    let owned_clean: String = clean.into_owned();
    println!("owned {owned_clean}");
    // SAFETY: these byte sequences are valid UTF-8.
    let unchecked_borrowed = unsafe { std::str::from_utf8_unchecked(&[b'r', 0xC3, 0xA9]) };
    // SAFETY: these byte sequences are valid UTF-8.
    let unchecked_owned =
        unsafe { String::from_utf8_unchecked(vec![b'c', b'a', b'f', 0xC3, 0xA9]) };
    println!("unchecked {unchecked_borrowed:?} {unchecked_owned:?}");
    if let Err(error) = "12x".parse::<u8>() {
        println!("{error:?} {error:#?}");
    }
}
