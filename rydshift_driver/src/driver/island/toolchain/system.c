// What an island's C library says of the host's system, which WASI's first version has no call
// for: its name, asked for through the module `rydshift`, whose errors are WASI's.

#include <errno.h>
#include <wasi/rydshift_numbering.h>
#include <stddef.h>
#include <stdint.h>

int32_t __rydshift_host_name(char *into, size_t capacity, size_t *length)
    __attribute__((__import_module__("rydshift"), __import_name__("host_name")));

int gethostname(char *name, size_t capacity) {
  size_t length = 0;
  int32_t error = __rydshift_host_name(name, capacity, &length);
  if (error) {
    errno = __rydshift_errno_from_wasi(error);
    return -1;
  }
  // The name ends with a nul, which it must leave room for.
  if (length >= capacity) {
    errno = ENAMETOOLONG;
    return -1;
  }
  name[length] = 0;
  return 0;
}
