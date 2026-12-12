//! An island's files, directories and working directory are the host's: what one island function
//! writes another reads, a file's permissions are set and read as the host's are, files and
//! directories are created with the modes asked for, a file's whole status and owners are the
//! host's, the working directory it changes is the process's, and its home, its temporary
//! directory, its program and its lists of paths are unix's. A file's lock is its open file's,
//! which another open of the file sees, the program's as well as the island's.

use std::fs;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::{Path, PathBuf};

/// Makes a raw pointer, which is what sets the function around it aside.
macro_rules! set_aside {
    () => {
        let _ = std::ptr::null::<u8>().wrapping_add(0);
    };
}

/// What a step gave, or the kind of error it failed with.
fn shown<T: std::fmt::Debug>(result: io::Result<T>) -> String {
    match result {
        Ok(value) => format!("{value:?}"),
        Err(error) => format!("failed: {:?}", error.kind()),
    }
}

/// A directory of this run's own under the host's temporary one.
pub fn island_scratch(name: &str) -> String {
    set_aside!();
    std::env::temp_dir()
        .join(format!("rydshift-{name}-{}", std::process::id()))
        .to_string_lossy()
        .into_owned()
}

/// Writes a file in a nested directory, then writes over two of its bytes, and gives its length.
pub fn island_write(directory: &str) -> String {
    set_aside!();
    let directory = Path::new(directory);
    let written = (|| -> io::Result<_> {
        fs::create_dir_all(directory.join("nested"))?;
        let mut file = fs::File::create(directory.join("nested").join("note.txt"))?;
        file.write_all(b"written in the island\n")?;
        file.seek(SeekFrom::Start(8))?;
        file.write_all(b"IN")?;
        file.sync_all()?;
        Ok(file.metadata()?.len())
    })();
    shown(written)
}

/// The text of the file at `path`, and where reading it to its end left its offset.
pub fn island_read(path: &str) -> String {
    set_aside!();
    let read = (|| -> io::Result<_> {
        let mut file = fs::File::open(path)?;
        let mut text = String::new();
        file.read_to_string(&mut text)?;
        let end = file.stream_position()?;
        file.seek(SeekFrom::Start(11))?;
        let mut word = [0_u8; 6];
        file.read_exact(&mut word)?;
        Ok((text, end, String::from_utf8_lossy(&word).into_owned()))
    })();
    shown(read)
}

/// Sets the permissions of the file at `path` to `mode`, and gives them as the host reads them.
pub fn island_mode(path: &str, mode: u32) -> String {
    set_aside!();
    let changed = (|| -> io::Result<_> {
        fs::set_permissions(path, fs::Permissions::from_mode(mode))?;
        let metadata = fs::metadata(path)?;
        Ok((
            format!("{:o}", metadata.permissions().mode() & 0o777),
            metadata.permissions().readonly(),
            metadata.is_file(),
        ))
    })();
    shown(changed)
}

/// The entries of `directory`, each by its name and whether it is a directory, in order.
pub fn island_listed(directory: &str) -> String {
    set_aside!();
    let listed = (|| -> io::Result<_> {
        let mut entries = Vec::new();
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            entries.push((
                entry.file_name().to_string_lossy().into_owned(),
                entry.file_type()?.is_dir(),
            ));
        }
        entries.sort();
        Ok(entries)
    })();
    shown(listed)
}

/// Renames a file, copies it back and gives what each holds.
pub fn island_moved(directory: &str) -> String {
    set_aside!();
    let directory = Path::new(directory);
    let moved = (|| -> io::Result<_> {
        let from = directory.join("nested").join("note.txt");
        let to = directory.join("moved.txt");
        fs::rename(&from, &to)?;
        let copied = fs::copy(&to, &from)?;
        Ok((copied, from.exists(), fs::read_to_string(&to)?.len()))
    })();
    shown(moved)
}

/// What unix's status of the file at `path` says, beside its directory's and `std`'s own.
pub fn island_status(path: &str) -> String {
    set_aside!();
    let status = (|| -> io::Result<_> {
        let file = fs::symlink_metadata(path)?;
        let directory = fs::metadata(Path::new(path).parent().unwrap_or(Path::new("/")))?;
        let modified = file
            .modified()?
            .duration_since(std::time::UNIX_EPOCH)
            .map_err(io::Error::other)?;
        Ok((
            (
                file.ino() != 0,
                file.ino() != directory.ino(),
                file.dev() == directory.dev(),
            ),
            (
                format!("{:o}", file.mode()),
                format!("{:o}", directory.mode() & 0o170_000),
                file.nlink(),
            ),
            (
                file.uid() == directory.uid(),
                file.gid() == directory.gid(),
                file.rdev(),
            ),
            (
                file.size() == file.len(),
                file.blksize() > 0,
                file.blocks() > 0,
            ),
            (
                i64::try_from(modified.as_secs()).ok() == Some(file.mtime()),
                i64::from(modified.subsec_nanos()) == file.mtime_nsec(),
            ),
            (
                file.file_type().is_block_device(),
                file.file_type().is_char_device(),
                file.file_type().is_fifo(),
                file.file_type().is_socket(),
            ),
        ))
    })();
    shown(status)
}

/// Creates a file and a directory with the modes given, and a copy of a file whose permissions
/// are not the default, and gives the permissions of each.
pub fn island_created(directory: &str) -> String {
    set_aside!();
    let directory = Path::new(directory);
    let created = (|| -> io::Result<_> {
        let private = directory.join("private.txt");
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&private)?
            .write_all(b"kept\n")?;
        let closed = directory.join("closed");
        fs::DirBuilder::new().mode(0o700).create(&closed)?;
        fs::set_permissions(&private, fs::Permissions::from_mode(0o640))?;
        let copy = directory.join("copy.txt");
        fs::copy(&private, &copy)?;
        let mode = |path: &Path| {
            fs::metadata(path)
                .map(|metadata| format!("{:o}", metadata.permissions().mode() & 0o7777))
        };
        let result = (mode(&private)?, mode(&closed)?, mode(&copy)?);
        fs::remove_file(&private)?;
        fs::remove_file(&copy)?;
        fs::remove_dir(&closed)?;
        Ok(result)
    })();
    shown(created)
}

/// Sets the owner and group of the file at `path` to the ones it has, by its path, its link and
/// its handle, and gives what each gave and whether they stayed.
pub fn island_owned(path: &str) -> String {
    set_aside!();
    let owned = (|| -> io::Result<_> {
        let before = fs::metadata(path)?;
        let by_path = std::os::unix::fs::chown(path, Some(before.uid()), Some(before.gid()));
        let by_link = std::os::unix::fs::lchown(path, None, Some(before.gid()));
        let by_handle = std::os::unix::fs::fchown(fs::File::open(path)?, Some(before.uid()), None);
        let after = fs::metadata(path)?;
        Ok((
            shown(by_path),
            shown(by_link),
            shown(by_handle),
            after.uid() == before.uid() && after.gid() == before.gid(),
        ))
    })();
    shown(owned)
}

/// A list of paths split and joined at unix's separator, and the program's file as an island
/// gives it.
pub fn island_paths(paths: &str) -> String {
    set_aside!();
    let split: Vec<PathBuf> = std::env::split_paths(paths).collect();
    let joined = std::env::join_paths(["/usr/bin", "/opt/tools"])
        .map(|joined| joined.to_string_lossy().into_owned());
    let refused = std::env::join_paths(["/usr/bin", "/a:b"]).map_err(|error| error.to_string());
    let program = std::env::current_exe().map(|program| program.to_string_lossy().into_owned());
    format!("{split:?} {joined:?} {refused:?}|{}", shown(program))
}

/// Changes the working directory to `directory`, reads a file by a path relative to it, and
/// changes back.
pub fn island_change_directory(directory: &str) -> String {
    set_aside!();
    let changed = (|| -> io::Result<_> {
        let before = std::env::current_dir()?;
        std::env::set_current_dir(directory)?;
        let inside = std::env::current_dir()? == Path::new(directory).canonicalize()?;
        let text = fs::read_to_string(Path::new("nested").join("note.txt"))?;
        std::env::set_current_dir(&before)?;
        Ok((
            inside,
            text.trim_end().to_owned(),
            std::env::current_dir()? == before,
        ))
    })();
    shown(changed)
}

/// What reading and removing what is not there fail with.
pub fn island_missing(directory: &str) -> String {
    set_aside!();
    let absent = Path::new(directory).join("absent");
    format!(
        "{} {} {}",
        shown(fs::read(&absent)),
        shown(fs::remove_file(&absent)),
        shown(fs::create_dir(directory)),
    )
}

/// Whether the island's home is the one `HOME` names.
pub fn island_home() -> String {
    set_aside!();
    let home: Option<PathBuf> = std::env::home_dir();
    format!("{}", home == std::env::var_os("HOME").map(PathBuf::from))
}

/// The island's temporary directory, which is the program's: `TMPDIR`, or `/tmp` where it is
/// not set.
pub fn island_temporary() -> String {
    set_aside!();
    std::env::temp_dir().to_string_lossy().into_owned()
}

/// What a try of a lock gave.
fn tried(result: Result<(), fs::TryLockError>) -> &'static str {
    match result {
        Ok(()) => "taken",
        Err(fs::TryLockError::WouldBlock) => "would block",
        Err(fs::TryLockError::Error(_)) => "error",
    }
}

/// Locks the file at `path` through one open of it and tries the locks through another: an
/// exclusive lock excludes both kinds, a shared one only the exclusive, and a lock is held until
/// the last handle of its open file, a clone among them, is dropped.
pub fn island_locks(path: &str) -> String {
    set_aside!();
    let locks = (|| -> io::Result<_> {
        let first = fs::File::open(path)?;
        let second = fs::File::open(path)?;
        first.lock()?;
        let excluded = (tried(second.try_lock()), tried(second.try_lock_shared()));
        first.lock_shared()?;
        let shared = (tried(second.try_lock_shared()), tried(second.try_lock()));
        second.unlock()?;
        let cloned = first.try_clone()?;
        drop(first);
        let held_by_clone = tried(second.try_lock());
        drop(cloned);
        let let_go = tried(second.try_lock());
        second.unlock()?;
        Ok((excluded, shared, held_by_clone, let_go))
    })();
    shown(locks)
}

/// Tries to lock the file at `path` through an open of the island's own.
pub fn island_try_lock(path: &str) -> String {
    set_aside!();
    shown(fs::File::open(path).map(|file| tried(file.try_lock())))
}

/// Removes `directory` and all it holds, and says whether it is still there.
pub fn island_removed(directory: &str) -> String {
    set_aside!();
    shown(fs::remove_dir_all(directory).map(|()| Path::new(directory).exists()))
}

pub fn main() {
    let directory = island_scratch("files");
    let note = format!("{directory}/nested/note.txt");
    println!("written: {}", island_write(&directory));
    println!("read: {}", island_read(&note));
    println!("mode: {}", island_mode(&note, 0o640));
    println!("read-only: {}", island_mode(&note, 0o444));
    println!("mode again: {}", island_mode(&note, 0o600));
    println!("status: {}", island_status(&note));
    println!("created: {}", island_created(&directory));
    println!("owned: {}", island_owned(&note));
    println!("locks: {}", island_locks(&note));
    let held = fs::File::open(&note).unwrap();
    held.lock().unwrap();
    println!("held by the program: {}", island_try_lock(&note));
    held.unlock().unwrap();
    println!("let go by the program: {}", island_try_lock(&note));
    let paths = island_paths("/usr/local/bin::/bin:");
    let (lists, program) = paths.split_once('|').unwrap_or((&paths, ""));
    println!("paths: {lists}");
    let own = std::env::current_exe().map(|own| own.to_string_lossy().into_owned());
    println!("program: {}", program == shown(own));
    println!("listed: {}", island_listed(&directory));
    println!("moved: {}", island_moved(&directory));
    println!("listed again: {}", island_listed(&directory));
    println!("changed directory: {}", island_change_directory(&directory));
    println!("missing: {}", island_missing(&directory));
    println!("home: {}", island_home());
    let temporary = island_temporary();
    println!(
        "temporary: {}",
        temporary == std::env::temp_dir().to_string_lossy()
    );
    println!("removed: {}", island_removed(&directory));
}
