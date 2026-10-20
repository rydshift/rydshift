// A library packaged to publish that uses a dependency the registry has no published translation
// of. A package imports its dependencies from their packages, so this one cannot be packaged.

//~? ERROR rydshift: a package imports its dependencies from their packages, and the registry has no published translation of `fixtures_dependency_base` that `package_unpublished` uses

pub fn greeting() -> &'static str {
    fixtures_dependency_base::GREETING
}
