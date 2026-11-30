use super::availability::{Availability, Since, Version};
use super::is_identifier;

#[test]
fn an_availability_is_read_as_an_attribute_writes_it() {
    let read = Availability::parse("macOS 26.0, iOS 26.1");
    assert_eq!(
        read,
        Some(Availability {
            macos: Since::Version(Version {
                major: 26,
                minor: 0
            }),
            ios: Since::Version(Version {
                major: 26,
                minor: 1
            }),
            catalyst: Since::Never,
        })
    );
    assert_eq!(Availability::parse("macOS 26, macOS 27"), None);
    assert_eq!(Availability::parse("visionOS 2.0"), None);
    assert_eq!(Availability::parse("macOS twenty"), None);
}

#[test]
fn a_proof_covers_what_it_proves_and_older() {
    let proof = Availability::parse("macOS 26.0, iOS 26.0").unwrap_or(Availability::ALWAYS);
    let older = Availability::parse("macOS 25.0").unwrap_or(Availability::ALWAYS);
    let newer = Availability::parse("macOS 27.0").unwrap_or(Availability::ALWAYS);
    let catalyst = Availability::parse("macCatalyst 26.0").unwrap_or(Availability::ALWAYS);
    assert!(proof.covers(older));
    assert!(!proof.covers(newer));
    assert!(!proof.covers(catalyst));
    assert!(proof.covers(Availability::ALWAYS));
    assert!(!Availability::ALWAYS.covers(older));
}

#[test]
fn an_identifier_is_of_any_script_s_letters() {
    for name in ["_name1", "māori", "ålandIslands"] {
        assert!(is_identifier(name), "{name}");
    }
    for text in ["ordered-same", "1name", ""] {
        assert!(!is_identifier(text), "{text}");
    }
}
