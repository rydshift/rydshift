// The locks of an island's files, which WASI's first version has no call for: `flock`, which the
// host takes on the open file the descriptor is, asked for through the module `rydshift`. The
// host's errors are WASI's, which the island numbers as its program's target does.

#include <errno.h>
#include <wasi/rydshift_numbering.h>
#include <stdint.h>

int32_t __rydshift_lock(int32_t fd, int32_t operation)
    __attribute__((__import_module__("rydshift"), __import_name__("lock")));

int flock(int fd, int operation) {
  int32_t error = __rydshift_lock(fd, operation);
  if (error) {
    errno = __rydshift_errno_from_wasi(error);
    return -1;
  }
  return 0;
}
