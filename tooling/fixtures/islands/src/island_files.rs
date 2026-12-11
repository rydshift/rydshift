//! An island's files, directories and working directory are the host's: what one island function
//! writes another reads, a file's permissions are set and read as the host's are, the working
//! directory it changes is the process's, and its home is the host's.

use std::fs;
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::os::unix::fs::PermissionsExt;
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
    println!("listed: {}", island_listed(&directory));
    println!("moved: {}", island_moved(&directory));
    println!("listed again: {}", island_listed(&directory));
    println!("changed directory: {}", island_change_directory(&directory));
    println!("missing: {}", island_missing(&directory));
    println!("home: {}", island_home());
    println!("removed: {}", island_removed(&directory));
}
