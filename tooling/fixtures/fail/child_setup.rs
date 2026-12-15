//@ backend: typescript
// A JavaScript host starts a child by a call that sets none of its process group, its supplementary
// groups or its root directory, and the program's code cannot run in the child: the child's
// program is not JavaScript.

use std::os::unix::process::CommandExt;
use std::process::Command;

pub fn grouped() {
    let mut command = Command::new("true");
    command.process_group(0);
    //~^ ERROR rydshift: no JavaScript host starts a child with a process group, supplementary groups or a root directory of its own, or runs code in it before its program
}

pub fn prepared() {
    let mut command = Command::new("true");
    // SAFETY: the closure touches nothing.
    unsafe {
        command.pre_exec(|| Ok(()));
        //~^ ERROR rydshift: no JavaScript host starts a child with a process group, supplementary groups or a root directory of its own, or runs code in it before its program
    }
}
