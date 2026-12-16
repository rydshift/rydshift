// The sockets of an island, which WASI's first version has no calls for: each is its host's, asked
// for through the module `rydshift_sockets`. A socket is a descriptor of the host's, so `read`,
// `write`, `close`, `poll` and `fcntl` reach it through WASI's own calls. An address crosses as
// the bytes of its `sockaddr`, of the internet's families or the Unix family. The host numbers
// families, types, levels, options, flags and errors as WASI does, and the island as its
// program's target does: each crosses translated.

#include <errno.h>
#include <netdb.h>
#include <netinet/in.h>
#include <stdint.h>
#include <stdlib.h>
#include <string.h>
#include <sys/socket.h>
#include <unistd.h>
#include <wasi/rydshift_numbering.h>

#define HOST(name)                                                             \
  __attribute__((__import_module__("rydshift_sockets"),                        \
                 __import_name__(#name)))

int32_t __rydshift_socket_open(int32_t family, int32_t type, int32_t protocol,
                               int32_t *opened) HOST(open);
int32_t __rydshift_socket_connect(int32_t fd, const void *address,
                                  uint32_t length) HOST(connect);
int32_t __rydshift_socket_bind(int32_t fd, const void *address,
                               uint32_t length) HOST(bind);
int32_t __rydshift_socket_listen(int32_t fd, int32_t backlog) HOST(listen);
int32_t __rydshift_socket_accept(int32_t fd, int32_t flags, int32_t *accepted,
                                 void *address, uint32_t *length) HOST(accept);
int32_t __rydshift_socket_local_address(int32_t fd, void *address,
                                        uint32_t *length) HOST(local_address);
int32_t __rydshift_socket_peer_address(int32_t fd, void *address,
                                       uint32_t *length) HOST(peer_address);
int32_t __rydshift_socket_send(int32_t fd, const void *data, size_t length,
                               int32_t flags, const void *address,
                               uint32_t address_length, size_t *sent) HOST(send);
int32_t __rydshift_socket_receive(int32_t fd, void *data, size_t length,
                                  int32_t flags, void *address,
                                  uint32_t *address_length,
                                  size_t *received) HOST(receive);
int32_t __rydshift_socket_shutdown(int32_t fd, int32_t how) HOST(shutdown);
int32_t __rydshift_socket_get_option(int32_t fd, int32_t level, int32_t name,
                                     void *value, uint32_t *length)
    HOST(get_option);
int32_t __rydshift_socket_set_option(int32_t fd, int32_t level, int32_t name,
                                     const void *value, uint32_t length)
    HOST(set_option);
// Looks `node` and `service` up, either of which may be absent, and writes each address found as
// a `struct sockaddr_in6`'s worth of bytes at `found`, up to `capacity` of them; `count` is how
// many there are. Answers 0 or an `EAI_` code, and the error number of `EAI_SYSTEM` in `error`.
int32_t __rydshift_socket_resolve(const char *node, size_t node_length,
                                  const char *service, size_t service_length,
                                  int32_t family, int32_t type, int32_t flags,
                                  void *found, size_t capacity, size_t *count,
                                  int32_t *error) HOST(resolve);
// The text the host's resolver gives the `EAI_` code `code`, of `length` bytes, of which up to
// `capacity` are written at `text`.
int32_t __rydshift_socket_resolve_message(int32_t code, char *text,
                                          size_t capacity, size_t *length)
    HOST(resolve_message);
int32_t __rydshift_socket_pipe(int32_t flags, int32_t *ends) HOST(pipe);
int32_t __rydshift_socket_pair(int32_t family, int32_t type, int32_t protocol,
                               int32_t *ends) HOST(pair);

static int failed(int32_t error) {
  errno = __rydshift_errno_from_wasi(error);
  return -1;
}

// `address`, of `length` bytes, copied into `into` with its family WASI's, as the host reads it;
// what does not fit an address of any family is left out, as `*length` then says.
static const void *to_host(const struct sockaddr *address, socklen_t *length,
                           struct sockaddr_storage *into) {
  if (address == NULL || *length < sizeof(sa_family_t))
    return address;
  if (*length > sizeof *into)
    *length = sizeof *into;
  memcpy(into, address, *length);
  into->ss_family = __rydshift_family_to_wasi(into->ss_family);
  return into;
}

// The family of the address the host wrote at `written`, of `length` bytes, made the island's.
static void from_host(struct sockaddr_storage *written, uint32_t length) {
  if (length >= sizeof(sa_family_t))
    written->ss_family = __rydshift_family_from_wasi(written->ss_family);
}

// Gives the caller's `address` of `*length` bytes the address the host wrote, as much as fits, and
// says in `*length` how long the whole is.
static void given(struct sockaddr *restrict address, socklen_t *restrict length,
                  const struct sockaddr_storage *written,
                  uint32_t written_length) {
  if (address == NULL || length == NULL)
    return;
  size_t fits = written_length < *length ? written_length : *length;
  memcpy(address, written, fits);
  *length = written_length;
}

int socket(int family, int type, int protocol) {
  int32_t opened;
  int32_t error = __rydshift_socket_open(
      __rydshift_family_to_wasi(family), __rydshift_socket_type_to_wasi(type),
      __rydshift_level_to_wasi(protocol), &opened);
  return error ? failed(error) : opened;
}

int connect(int fd, const struct sockaddr *address, socklen_t length) {
  struct sockaddr_storage host;
  const void *to = to_host(address, &length, &host);
  int32_t error = __rydshift_socket_connect(fd, to, length);
  return error ? failed(error) : 0;
}

int bind(int fd, const struct sockaddr *address, socklen_t length) {
  struct sockaddr_storage host;
  const void *to = to_host(address, &length, &host);
  int32_t error = __rydshift_socket_bind(fd, to, length);
  return error ? failed(error) : 0;
}

int listen(int fd, int backlog) {
  int32_t error = __rydshift_socket_listen(fd, backlog);
  return error ? failed(error) : 0;
}

int accept4(int fd, struct sockaddr *restrict address,
            socklen_t *restrict length, int flags) {
  if (flags & ~(SOCK_NONBLOCK | SOCK_CLOEXEC))
    return failed(EINVAL);
  struct sockaddr_storage peer;
  uint32_t peer_length = sizeof peer;
  int32_t accepted;
  int32_t error = __rydshift_socket_accept(
      fd, __rydshift_socket_type_to_wasi(flags), &accepted, &peer, &peer_length);
  if (error)
    return failed(error);
  from_host(&peer, peer_length);
  given(address, length, &peer, peer_length);
  return accepted;
}

int accept(int fd, struct sockaddr *restrict address,
           socklen_t *restrict length) {
  return accept4(fd, address, length, 0);
}

int getsockname(int fd, struct sockaddr *restrict address,
                socklen_t *restrict length) {
  struct sockaddr_storage local;
  uint32_t local_length = sizeof local;
  int32_t error = __rydshift_socket_local_address(fd, &local, &local_length);
  if (error)
    return failed(error);
  from_host(&local, local_length);
  given(address, length, &local, local_length);
  return 0;
}

int getpeername(int fd, struct sockaddr *restrict address,
                socklen_t *restrict length) {
  struct sockaddr_storage peer;
  uint32_t peer_length = sizeof peer;
  int32_t error = __rydshift_socket_peer_address(fd, &peer, &peer_length);
  if (error)
    return failed(error);
  from_host(&peer, peer_length);
  given(address, length, &peer, peer_length);
  return 0;
}

ssize_t sendto(int fd, const void *data, size_t length, int flags,
               const struct sockaddr *address, socklen_t address_length) {
  size_t sent;
  struct sockaddr_storage host;
  if (address == NULL)
    address_length = 0;
  const void *to = to_host(address, &address_length, &host);
  int32_t error = __rydshift_socket_send(
      fd, data, length, __rydshift_message_flags_to_wasi(flags), to,
      address_length, &sent);
  return error ? failed(error) : (ssize_t)sent;
}

ssize_t send(int fd, const void *data, size_t length, int flags) {
  return sendto(fd, data, length, flags, NULL, 0);
}

ssize_t recvfrom(int fd, void *restrict data, size_t length, int flags,
                 struct sockaddr *restrict address,
                 socklen_t *restrict address_length) {
  struct sockaddr_storage from;
  uint32_t from_length = sizeof from;
  size_t received;
  int32_t error = __rydshift_socket_receive(
      fd, data, length, __rydshift_message_flags_to_wasi(flags), &from,
      &from_length, &received);
  if (error)
    return failed(error);
  from_host(&from, from_length);
  given(address, address_length, &from, from_length);
  return (ssize_t)received;
}

ssize_t recv(int fd, void *data, size_t length, int flags) {
  return recvfrom(fd, data, length, flags, NULL, NULL);
}

int shutdown(int fd, int how) {
  int32_t error =
      __rydshift_socket_shutdown(fd, __rydshift_shutdown_to_wasi(how));
  return error ? failed(error) : 0;
}

int getsockopt(int fd, int level, int name, void *restrict value,
               socklen_t *restrict length) {
  uint32_t written = *length;
  int32_t error = __rydshift_socket_get_option(
      fd, __rydshift_level_to_wasi(level), __rydshift_option_to_wasi(level, name),
      value, &written);
  if (error)
    return failed(error);
  *length = written;
  // What the socket's own options read is numbered as the rest.
  if (level == SOL_SOCKET && written == sizeof(int)) {
    int read;
    memcpy(&read, value, sizeof read);
    if (name == SO_ERROR)
      read = __rydshift_errno_from_wasi(read);
    else if (name == SO_TYPE)
      read = __rydshift_socket_type_from_wasi(read);
    else if (name == SO_DOMAIN)
      read = __rydshift_family_from_wasi(read);
    else if (name == SO_PROTOCOL)
      read = __rydshift_level_from_wasi(read);
    memcpy(value, &read, sizeof read);
  }
  return 0;
}

int setsockopt(int fd, int level, int name, const void *value,
               socklen_t length) {
  int32_t error = __rydshift_socket_set_option(
      fd, __rydshift_level_to_wasi(level), __rydshift_option_to_wasi(level, name),
      value, length);
  return error ? failed(error) : 0;
}

int pipe2(int ends[2], int flags) {
  int32_t opened[2];
  int32_t error =
      __rydshift_socket_pipe(__rydshift_status_flags_to_wasi(flags), opened);
  if (error)
    return failed(error);
  ends[0] = opened[0];
  ends[1] = opened[1];
  return 0;
}

int pipe(int ends[2]) { return pipe2(ends, 0); }

int socketpair(int family, int type, int protocol, int ends[2]) {
  int32_t opened[2];
  int32_t error = __rydshift_socket_pair(
      __rydshift_family_to_wasi(family), __rydshift_socket_type_to_wasi(type),
      __rydshift_level_to_wasi(protocol), opened);
  if (error)
    return failed(error);
  ends[0] = opened[0];
  ends[1] = opened[1];
  return 0;
}

// One entry of the list `getaddrinfo` answers, with its address beside it, freed as one.
struct entry {
  struct addrinfo info;
  struct sockaddr_in6 address;
};

void freeaddrinfo(struct addrinfo *list) {
  while (list != NULL) {
    struct addrinfo *next = list->ai_next;
    free(list->ai_canonname);
    free(list);
    list = next;
  }
}

// The entries of `count` addresses at `found`, each of every socket type `type` names, the
// first named `node` where `flags` ask for a canonical name.
static int entries(const struct sockaddr_in6 *found, size_t count,
                   const char *node, int type, int protocol, int flags,
                   struct addrinfo **result) {
  static const int both[] = {SOCK_STREAM, SOCK_DGRAM};
  const int *types = type == 0 ? both : &type;
  size_t type_count = type == 0 ? 2 : 1;
  struct addrinfo *first = NULL;
  struct addrinfo **last = &first;
  for (size_t index = 0; index < count; index++) {
    for (size_t kind = 0; kind < type_count; kind++) {
      struct entry *entry = calloc(1, sizeof *entry);
      if (entry == NULL) {
        freeaddrinfo(first);
        return EAI_MEMORY;
      }
      entry->address = found[index];
      entry->info.ai_family = entry->address.sin6_family;
      entry->info.ai_socktype = types[kind];
      entry->info.ai_protocol =
          protocol != 0 ? protocol
                        : (types[kind] == SOCK_STREAM ? IPPROTO_TCP
                                                      : IPPROTO_UDP);
      entry->info.ai_addrlen = entry->address.sin6_family == AF_INET
                                   ? sizeof(struct sockaddr_in)
                                   : sizeof(struct sockaddr_in6);
      entry->info.ai_addr = (struct sockaddr *)&entry->address;
      if (first == NULL && (flags & AI_CANONNAME) && node != NULL) {
        entry->info.ai_canonname = strdup(node);
        if (entry->info.ai_canonname == NULL) {
          free(entry);
          return EAI_MEMORY;
        }
      }
      *last = &entry->info;
      last = &entry->info.ai_next;
    }
  }
  *result = first;
  return 0;
}

int getaddrinfo(const char *restrict node, const char *restrict service,
                const struct addrinfo *restrict hints,
                struct addrinfo **restrict result) {
  int family = hints == NULL ? AF_UNSPEC : hints->ai_family;
  int type = hints == NULL ? 0 : hints->ai_socktype;
  int protocol = hints == NULL ? 0 : hints->ai_protocol;
  int flags = hints == NULL ? 0 : hints->ai_flags;
  if (node == NULL && service == NULL)
    return EAI_NONAME;
  if (family != AF_UNSPEC && family != AF_INET && family != AF_INET6)
    return EAI_FAMILY;
  if (type != 0 && type != SOCK_STREAM && type != SOCK_DGRAM)
    return EAI_SOCKTYPE;
  size_t capacity = 8;
  for (;;) {
    struct sockaddr_in6 *found = calloc(capacity, sizeof *found);
    if (found == NULL)
      return EAI_MEMORY;
    size_t count = 0;
    int32_t error = 0;
    int32_t code = __rydshift_address_error_from_wasi(__rydshift_socket_resolve(
        node, node == NULL ? 0 : strlen(node), service,
        service == NULL ? 0 : strlen(service), __rydshift_family_to_wasi(family),
        __rydshift_socket_type_to_wasi(type), flags, found, capacity, &count,
        &error));
    if (code == 0 && count > capacity) {
      free(found);
      capacity = count;
      continue;
    }
    if (code == 0) {
      for (size_t index = 0; index < count; index++)
        found[index].sin6_family = __rydshift_family_from_wasi(found[index].sin6_family);
      code = entries(found, count, node, type, protocol, flags, result);
    }
    free(found);
    if (code == EAI_SYSTEM)
      errno = __rydshift_errno_from_wasi(error);
    return code;
  }
}

const char *gai_strerror(int code) {
  static _Thread_local char text[256];
  size_t length = 0;
  if (__rydshift_socket_resolve_message(__rydshift_address_error_to_wasi(code),
                                        text, sizeof text - 1, &length) != 0)
    length = 0;
  text[length < sizeof text - 1 ? length : sizeof text - 1] = '\0';
  return text;
}
