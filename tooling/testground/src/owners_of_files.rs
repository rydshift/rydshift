//! Covers: fixtures::file_owners.
//! `std::os::unix::fs::{chown, lchown}`: an owner and a group given again, each alone and
//! neither, of a file, of what a link names and of the link itself; and what a path that names
//! nothing, or holds a NUL byte, is refused with.

use std::fs;
use std::os::unix::fs::{MetadataExt, chown, lchown, symlink};
use std::path::Path;

fn owners(path: &Path) -> (u32, u32) {
    let metadata = fs::symlink_metadata(path).unwrap();
    (metadata.uid(), metadata.gid())
}

pub fn main() {
    let base = std::env::temp_dir().join(format!("rydshift-owners-{}", std::process::id()));
    fs::create_dir_all(&base).unwrap();
    let file = base.join("file");
    fs::write(&file, "held").unwrap();
    let link = base.join("link");
    symlink(&file, &link).unwrap();
    let dangling = base.join("dangling");
    symlink(base.join("nothing"), &dangling).unwrap();

    let before = owners(&file);
    println!("{:?}", chown(&file, Some(before.0), Some(before.1)));
    println!("{:?}", chown(file.as_path(), Some(before.0), None));
    println!("{:?}", chown(file.to_str().unwrap(), None, Some(before.1)));
    println!("{:?}", chown(link.clone(), None, None));
    println!("{:?}", lchown(&link, Some(before.0), Some(before.1)));
    println!("{} {}", owners(&file) == before, owners(&link) == before);

    println!("{:?}", lchown(&dangling, Some(before.0), None));
    println!("{:?}", chown(&dangling, Some(before.0), None));
    println!("{:?}", lchown(base.join("nothing"), None, None));
    println!("{:?}", chown("a\0b", None, None));
    fs::remove_dir_all(&base).unwrap();
}
