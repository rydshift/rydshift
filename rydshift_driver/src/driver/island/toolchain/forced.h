/* Included before each C file a build script compiles for an island. A library of the BoringSSL
 * family, AWS-LC among them, takes WASI to have neither sockets nor threads and drops its locks;
 * an island has both where its target has threads, so the library keeps them as on unix. */
#if defined(__has_include)
#if __has_include(<openssl/target.h>)
#include <openssl/target.h>
#if defined(OPENSSL_HEADER_TARGET_H) && defined(OPENSSL_WASM_WASI)
#undef OPENSSL_NO_SOCK
#if defined(_REENTRANT)
#undef OPENSSL_NO_THREADS_CORRUPT_MEMORY_AND_LEAK_SECRETS_IF_THREADED
#define OPENSSL_THREADS
#endif
#endif
#endif
#endif
