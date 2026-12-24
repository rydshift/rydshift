use std::cell::RefCell;
use std::path::{Path, PathBuf};

use rydshift_ir::capacity::StringCapacity::{Observed, Unobserved};

use super::{Analysis, place_generated};
use crate::pipeline::settled::Told;

/// A directory of its own for `test`, empty.
fn scratch(test: &str) -> Result<PathBuf, String> {
    let directory =
        std::env::temp_dir().join(format!("rydshift-resume-{test}-{}", std::process::id()));
    super::remove_directory(&directory)?;
    std::fs::create_dir_all(&directory).map_err(|error| error.to_string())?;
    Ok(directory)
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    path.parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| std::fs::write(path, text))
        .map_err(|error| error.to_string())
}

#[test]
fn a_build_stopped_before_it_finished_keeps_what_it_analysed() -> Result<(), String> {
    let root = scratch("stopped")?;
    let directory = root.join("cache/one");
    let analysed = directory.join("host/debug/libdep.rmeta");
    let kept = directory.join("links/dep.json");
    let other = directory.join("debug/build-script");

    // What is there with no record was analysed by whatever, and is cleared.
    for path in [&analysed, &kept, &other] {
        write(path, "before")?;
    }
    let stopped = Analysis::open(&directory, "host", "first")?;
    assert!(!analysed.exists() && !kept.exists() && other.exists());

    // The build stops with one crate analysed, and nothing after that runs.
    write(&analysed, "analysis")?;
    write(&kept, "ir")?;
    drop(stopped);
    Analysis::open(&directory, "host", "first")?;
    assert!(analysed.exists() && kept.exists());

    Analysis::open(&directory, "host", "second")?;
    assert!(!analysed.exists() && !kept.exists() && other.exists());
    super::remove_directory(&root)
}

#[test]
fn the_package_is_analysed_again_only_under_another_stamp() -> Result<(), String> {
    let root = scratch("package")?;
    let directory = root.join("cache/one");
    let cleaned = RefCell::new(Vec::new());
    let clean = |name: &str| -> Result<(), String> {
        cleaned.borrow_mut().push(name.to_owned());
        Ok(())
    };
    let mut analysis = Analysis::open(&directory, "host", "first")?;
    assert_eq!(
        analysis.ready_package("app", "back end 1", Told::first(Unobserved), &clean)?,
        Told::first(Unobserved)
    );
    let generated = analysis.package("app").generated().join("lib-app/index.ts");
    write(&generated, "code")?;
    write(&analysis.links().join("dep.json"), "ir")?;

    // A later build finds it as it was left, and what it was told with it.
    let mut again = Analysis::open(&directory, "host", "first")?;
    cleaned.borrow_mut().clear();
    again.ready_package("app", "back end 1", Told::first(Unobserved), &clean)?;
    assert!(generated.exists() && cleaned.borrow().is_empty());
    let told_after = Told::first(Observed);
    again.restart_package("app", "back end 1", &told_after, &clean)?;
    assert!(!generated.exists());
    let mut told = Analysis::open(&directory, "host", "first")?;
    assert_eq!(
        told.ready_package("app", "back end 1", Told::first(Unobserved), &clean)?,
        told_after
    );

    // Another back end generates the package again and leaves the dependencies.
    write(&generated, "code")?;
    told.ready_package("app", "back end 2", Told::first(Unobserved), &clean)?;
    assert!(!generated.exists() && told.links().join("dep.json").exists());

    // Another package analysed here leaves this one's files, which a later build of it finds.
    write(&generated, "code")?;
    cleaned.borrow_mut().clear();
    told.ready_package("tool", "back end 2", Told::first(Unobserved), &clean)?;
    told.ready_package("app", "back end 2", Told::first(Unobserved), &clean)?;
    assert_eq!(*cleaned.borrow(), ["tool"]);
    assert!(generated.exists());
    super::remove_directory(&root)
}

#[test]
fn a_package_whose_cleaning_failed_is_cleaned_by_the_next_build() -> Result<(), String> {
    let root = scratch("cleaning")?;
    let directory = root.join("cache/one");
    let mut analysis = Analysis::open(&directory, "host", "first")?;
    analysis.ready_package("app", "1", Told::first(Unobserved), &|_| Ok(()))?;
    let failing = |_: &str| Err("stopped".to_owned());
    assert!(
        analysis
            .ready_package("app", "2", Told::first(Unobserved), &failing)
            .is_err()
    );
    let cleaned = RefCell::new(Vec::new());
    let mut again = Analysis::open(&directory, "host", "first")?;
    again.ready_package("app", "1", Told::first(Unobserved), &|name| {
        cleaned.borrow_mut().push(name.to_owned());
        Ok(())
    })?;
    assert_eq!(*cleaned.borrow(), ["app"]);
    super::remove_directory(&root)
}

#[test]
fn a_record_that_cannot_be_read_vouches_for_nothing() -> Result<(), String> {
    let root = scratch("unreadable")?;
    let directory = root.join("cache/one");
    let kept = Analysis::open(&directory, "host", "first")?
        .links()
        .join("dep.json");
    write(&kept, "ir")?;
    write(&root.join("cache/one.json"), "{\"analysis\":")?;
    Analysis::open(&directory, "host", "first")?;
    assert!(!kept.exists());
    super::remove_directory(&root)
}

#[test]
fn what_each_crate_generated_is_put_together() -> Result<(), String> {
    let root = scratch("placed")?;
    let (generated, out) = (root.join("generated"), root.join("out"));
    write(&generated.join("lib-app/index.ts"), "library")?;
    write(&generated.join("bin-app/bin/app.ts"), "binary")?;
    place_generated(&generated, &out)?;
    let read =
        |path: &str| std::fs::read_to_string(out.join(path)).map_err(|error| error.to_string());
    assert_eq!(read("index.ts")?, "library");
    assert_eq!(read("bin/app.ts")?, "binary");
    place_generated(&root.join("absent"), &out)?;
    super::remove_directory(&root)
}
