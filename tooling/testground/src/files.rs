//! Covers: fixtures::file_system.
//! `std::fs`: files written, read, sought, truncated and cloned; what `stat` says of them,
//! their permissions and times; directories made, read and removed; links, copies and renames;
//! and the error each refusal gives.

use std::fs::{self, DirBuilder, File, FileTimes, OpenOptions, Permissions};
use std::io::{BufRead, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// A directory of this run's own, which no other run touches.
fn base() -> PathBuf {
    let base = std::env::temp_dir().join(format!("rydshift-fs-{}", std::process::id()));
    fs::create_dir_all(&base).unwrap();
    fs::canonicalize(&base).unwrap()
}

/// `path` from `base`, which the output never shows, as it names the run.
fn shown(base: &Path, path: &Path) -> String {
    path.strip_prefix(base).unwrap().display().to_string()
}

fn files(base: &Path) {
    let path = base.join("notes.txt");
    fs::write(&path, "hello\nworld\n").unwrap();
    println!("{:?}", fs::read_to_string(&path).unwrap());
    let bytes = fs::read(&path).unwrap();
    println!("{} {}", bytes.len(), bytes.capacity());
    let mut read = Vec::new();
    File::open(&path).unwrap().read_to_end(&mut read).unwrap();
    println!("{} {}", read.len(), read.capacity());

    let mut appended = OpenOptions::new().append(true).open(&path).unwrap();
    writeln!(appended, "more {}", 3).unwrap();
    drop(appended);
    println!("{:?}", fs::read_to_string(&path).unwrap());

    let mut file = File::open(&path).unwrap();
    println!("{:?}", file.seek(SeekFrom::Start(6)));
    let mut rest = String::new();
    file.read_to_string(&mut rest).unwrap();
    println!("{rest:?} {:?}", file.stream_position());
    println!(
        "{:?} {:?}",
        file.seek(SeekFrom::End(-3)),
        file.seek(SeekFrom::Current(-2))
    );
    println!("{:?}", file.seek(SeekFrom::Current(-100)));
    let mut two = [0u8; 2];
    file.read_exact(&mut two).unwrap();
    println!(
        "{two:?} {:?}",
        file.read_exact(&mut [0u8; 9]).map_err(|error| error.kind())
    );

    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .unwrap();
    file.set_len(5).unwrap();
    println!("{:?}", fs::read_to_string(&path).unwrap());
    file.set_len(7).unwrap();
    println!("{:?}", fs::read(&path).unwrap());
    file.sync_all().unwrap();
    file.sync_data().unwrap();
    let mut first = File::open(&path).unwrap();
    let mut second = first.try_clone().unwrap();
    first.read_exact(&mut two).unwrap();
    println!("{two:?} {:?}", second.stream_position());
    second.seek(SeekFrom::Start(1)).unwrap();
    println!("{:?}", first.stream_position());

    let mut written = File::create(&path).unwrap();
    written.write_all(b"written whole\n").unwrap();
    written.seek(SeekFrom::Start(8)).unwrap();
    written.write_all(b"WHOLE").unwrap();
    println!(
        "{:?} {:?}",
        written.stream_position(),
        fs::read_to_string(&path).unwrap()
    );
}

#[expect(
    clippy::suspicious_open_options,
    clippy::nonsensical_open_options,
    reason = "the fixture holds the options Rust refuses: creation without write access, and append with truncate"
)]
fn refusals(base: &Path) {
    let missing = base.join("missing");
    println!("{:?}", File::open(&missing).unwrap_err());
    println!("{:?}", OpenOptions::new().open(&missing).unwrap_err());
    println!(
        "{:?}",
        OpenOptions::new().create(true).open(&missing).unwrap_err()
    );
    println!(
        "{:?}",
        OpenOptions::new()
            .append(true)
            .truncate(true)
            .open(&missing)
            .unwrap_err()
    );
    let path = base.join("once");
    File::create_new(&path).unwrap();
    println!(
        "{:?}",
        File::create_new(&path).map_err(|error| error.kind())
    );
    println!("{:?}", File::open("nul\0inside").unwrap_err());
    println!("{:?}", fs::read_link(&path).map_err(|error| error.kind()));
    println!("{:?}", fs::remove_dir(&path).map_err(|error| error.kind()));
    println!(
        "{:?}",
        fs::read_dir(&path).map_err(|error| error.raw_os_error())
    );
}

fn metadata(base: &Path) {
    let path = base.join("data.bin");
    fs::write(&path, [1u8, 2, 3, 4]).unwrap();
    let found = fs::metadata(&path).unwrap();
    println!(
        "{} {} {} {}",
        found.len(),
        found.is_file(),
        found.is_dir(),
        found.is_symlink()
    );
    println!(
        "{:?} {:?}",
        found.file_type(),
        fs::metadata(base).unwrap().file_type().is_dir()
    );
    fs::set_permissions(&path, Permissions::from_mode(0o640)).unwrap();
    let permissions = fs::metadata(&path).unwrap().permissions();
    println!(
        "{:?} {:o} {}",
        permissions,
        permissions.mode() & 0o777,
        permissions.readonly()
    );
    let mut changed = permissions.clone();
    changed.set_readonly(true);
    println!("{:?} {}", changed, changed == permissions);
    File::open(&path).unwrap().set_permissions(changed).unwrap();
    println!(
        "{:o} {}",
        fs::metadata(&path).unwrap().mode() & 0o777,
        fs::metadata(&path).unwrap().permissions().readonly()
    );
    let mut mode = Permissions::from_mode(0o4755);
    mode.set_mode(0o1777 | 0o040000);
    println!("{mode:?}");
    fs::set_permissions(&path, Permissions::from_mode(0o600)).unwrap();

    let at = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000);
    let times = FileTimes::new()
        .set_modified(at)
        .set_accessed(at + Duration::from_secs(5));
    println!("{:?}", FileTimes::new().set_modified(at));
    File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_times(times)
        .unwrap();
    let found = fs::metadata(&path).unwrap();
    println!(
        "{:?} {:?}",
        found
            .modified()
            .unwrap()
            .duration_since(SystemTime::UNIX_EPOCH),
        found.accessed().unwrap() == at + Duration::from_secs(5)
    );
    println!(
        "{} {} {} {}",
        found.mtime(),
        found.mtime_nsec(),
        found.atime(),
        found.size()
    );
    File::options()
        .write(true)
        .open(&path)
        .unwrap()
        .set_modified(at + Duration::from_millis(1_500))
        .unwrap();
    println!(
        "{} {}",
        fs::metadata(&path).unwrap().mtime(),
        fs::metadata(&path).unwrap().mtime_nsec()
    );
}

fn directories(base: &Path) {
    let nested = base.join("tree/a/b/c");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir_all(&nested).unwrap();
    println!(
        "{:?}",
        fs::create_dir(&nested).map_err(|error| error.kind())
    );
    let mut builder = DirBuilder::new();
    builder.recursive(true).mode(0o750);
    println!("{builder:?}");
    builder.create(base.join("tree/d/e")).unwrap();
    println!(
        "{:o}",
        fs::metadata(base.join("tree/d/e"))
            .unwrap()
            .permissions()
            .mode()
            & 0o777
    );
    for name in ["x", "y", "z"] {
        fs::write(base.join("tree").join(name), name).unwrap();
    }
    let mut names = Vec::new();
    for entry in fs::read_dir(base.join("tree")).unwrap() {
        let entry = entry.unwrap();
        let kind = entry.file_type().unwrap();
        names.push(format!(
            "{} {} {} {}",
            entry.file_name().to_string_lossy(),
            kind.is_dir(),
            entry.metadata().unwrap().len() > 0 || kind.is_dir(),
            shown(base, &entry.path())
        ));
    }
    names.sort();
    println!("{names:?}");
    println!(
        "{:?}",
        fs::remove_dir(base.join("tree")).map_err(|error| error.kind())
    );
    println!(
        "{} {:?}",
        base.join("tree").exists(),
        base.join("tree").try_exists()
    );
    println!(
        "{} {}",
        base.join("tree/x").is_file(),
        base.join("tree/a").is_dir()
    );
}

#[expect(
    deprecated,
    reason = "the fixture holds `soft_link`, which links as `symlink` does"
)]
fn links(base: &Path) {
    let original = base.join("tree/x");
    let hard = base.join("hard");
    fs::hard_link(&original, &hard).unwrap();
    println!(
        "{} {:?}",
        fs::metadata(&original).unwrap().nlink(),
        fs::read_to_string(&hard)
    );
    let soft = base.join("soft");
    std::os::unix::fs::symlink("tree/y", &soft).unwrap();
    println!(
        "{:?} {:?}",
        fs::read_link(&soft).unwrap(),
        fs::read_to_string(&soft)
    );
    println!(
        "{} {}",
        fs::symlink_metadata(&soft).unwrap().is_symlink(),
        soft.is_symlink()
    );
    println!("{}", shown(base, &fs::canonicalize(&soft).unwrap()));
    let directory_link = base.join("dir-link");
    fs::soft_link("tree/a", &directory_link).unwrap();
    fs::remove_dir_all(&directory_link).unwrap();
    println!(
        "{} {}",
        directory_link.exists(),
        base.join("tree/a/b/c").is_dir()
    );

    let copied = base.join("copied");
    println!("{:?}", fs::copy(&original, &copied));
    println!("{:?}", fs::copy(base.join("tree"), &copied).unwrap_err());
    fs::rename(&copied, base.join("renamed")).unwrap();
    println!(
        "{} {}",
        copied.exists(),
        fs::read_to_string(base.join("renamed")).unwrap()
    );
    fs::remove_file(base.join("renamed")).unwrap();
    println!(
        "{:?}",
        fs::remove_file(base.join("renamed")).map_err(|error| error.kind())
    );
    println!("{:?}", fs::exists(base.join("renamed")));
}

fn buffered(base: &Path) {
    let path = base.join("lines");
    let mut writer = File::create_buffered(&path).unwrap();
    for line in ["one", "two", "three"] {
        writeln!(writer, "{line}").unwrap();
    }
    drop(writer);
    let lines: Vec<String> = File::open_buffered(&path)
        .unwrap()
        .lines()
        .map(Result::unwrap)
        .collect();
    println!("{lines:?}");
    println!(
        "{:?}",
        OpenOptions::new().read(true).mode(0o600).custom_flags(0)
    );
    let relative = std::path::absolute("a/./b/").unwrap();
    println!(
        "{} {}",
        relative.ends_with("a/b"),
        relative.to_string_lossy().ends_with('/')
    );
    println!("{:?}", std::path::absolute("//x/./y"));
    println!(
        "{:?}",
        std::path::absolute("").map_err(|error| error.to_string())
    );
}

pub fn main() {
    let base = base();
    files(&base);
    refusals(&base);
    metadata(&base);
    directories(&base);
    links(&base);
    buffered(&base);
    fs::remove_dir_all(&base).unwrap();
    println!("{}", base.exists());
}
