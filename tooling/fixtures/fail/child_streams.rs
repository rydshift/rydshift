// A child's stream made of a file: the command would own the file's descriptor and hand it to the
// child, which neither runtime's command holds.

use std::fs::File;
use std::process::Command;

pub fn written(file: File) -> bool {
    Command::new("true").stdout(file).status().is_ok()
    //~^ ERROR rydshift: a child's stream made of anything but a `Stdio`
}
