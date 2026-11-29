//@ backend: typescript
// A file's lock is `flock`, which Node and a browser name none of: a lock another process holds
// would go unseen, so each call that takes, tries or lets go of one is an error where it is.

use std::fs::File;
use std::io;

pub fn locked(file: &File) -> io::Result<()> {
    file.lock()
    //~^ ERROR rydshift: the TypeScript back end does not translate the locks of `File`
}

pub fn shared(file: &File) -> io::Result<()> {
    file.lock_shared()
    //~^ ERROR rydshift: the TypeScript back end does not translate the locks of `File`
}

pub fn tried(file: &File) -> bool {
    file.try_lock().is_ok()
    //~^ ERROR rydshift: the TypeScript back end does not translate the locks of `File`
}

pub fn tried_shared(file: &File) -> bool {
    file.try_lock_shared().is_ok()
    //~^ ERROR rydshift: the TypeScript back end does not translate the locks of `File`
}

pub fn unlocked(file: &File) -> io::Result<()> {
    file.unlock()
    //~^ ERROR rydshift: the TypeScript back end does not translate the locks of `File`
}
