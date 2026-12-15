//! Where the library refuses -1 as a descriptor, in the `from_raw_fd` of a type that calls
//! another's: the line of the library's own `expect`.

use std::io;
use std::os::fd::FromRawFd;

use super::record_caught;

pub(super) fn record() -> io::Result<()> {
    record_caught("fileFromRawFd", || {
        #[expect(
            unsafe_code,
            reason = "the number is refused, and no descriptor is owned"
        )]
        // SAFETY: the number is refused before anything owns it.
        let _file = unsafe { std::fs::File::from_raw_fd(-1) };
    })?;
    record_caught("descriptorFromRawFd", || {
        #[expect(
            unsafe_code,
            reason = "the number is refused, and no descriptor is owned"
        )]
        // SAFETY: the number is refused before anything owns it.
        let _reader = unsafe { std::io::PipeReader::from_raw_fd(-1) };
    })
}
