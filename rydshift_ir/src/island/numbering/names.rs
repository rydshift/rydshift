//! The names an island numbers as the program's target does, as WASI's `libc` crate, the island's
//! additions to it and musl's `netdb.h` declare them, with the family each is one of and WASI's
//! value of it.

use super::{CWidth, Family};

macro_rules! libc_names {
    ($($variant:ident => $name:literal: $width:ident, $family:ident, $wasi:expr,)*) => {
        /// A name of the C library an island numbers as the program's target does.
        #[derive(
            serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash,
            Debug,
        )]
        pub enum LibcName {
            $($variant,)*
        }

        impl LibcName {
            /// Every name, in the order WASI's `libc` crate declares them.
            pub const ALL: &[LibcName] = &[$(LibcName::$variant,)*];

            /// The name as C and the `libc` crate write it.
            pub const fn name(self) -> &'static str {
                match self {
                    $(LibcName::$variant => $name,)*
                }
            }

            /// How wide its value is in C.
            pub const fn width(self) -> CWidth {
                match self {
                    $(LibcName::$variant => CWidth::$width,)*
                }
            }

            /// The family whose values its value is told from.
            pub const fn family(self) -> Family {
                match self {
                    $(LibcName::$variant => Family::$family,)*
                }
            }

            /// WASI's value of it, which the island's C library and its host take.
            pub const fn wasi(self) -> i64 {
                match self {
                    $(LibcName::$variant => $wasi,)*
                }
            }

            /// The name `name` writes, where it is one.
            pub fn parse(name: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|known| known.name() == name)
            }
        }
    };
}

libc_names! {
    FGetfd => "F_GETFD": Int, FileCommand, 1,
    FSetfd => "F_SETFD": Int, FileCommand, 2,
    FGetfl => "F_GETFL": Int, FileCommand, 3,
    FSetfl => "F_SETFL": Int, FileCommand, 4,
    FdCloexec => "FD_CLOEXEC": Int, DescriptorFlag, 1,
    OAppend => "O_APPEND": Int, OpenFlag, 1,
    ODsync => "O_DSYNC": Int, OpenFlag, 2,
    ONonblock => "O_NONBLOCK": Int, OpenFlag, 4,
    ORsync => "O_RSYNC": Int, OpenFlag, 8,
    OSync => "O_SYNC": Int, OpenFlag, 16,
    OCreat => "O_CREAT": Int, OpenFlag, 4096,
    ODirectory => "O_DIRECTORY": Int, OpenFlag, 8192,
    OExcl => "O_EXCL": Int, OpenFlag, 16384,
    OTrunc => "O_TRUNC": Int, OpenFlag, 32768,
    ONofollow => "O_NOFOLLOW": Int, OpenFlag, 16777216,
    OExec => "O_EXEC": Int, OpenFlag, 33554432,
    ORdonly => "O_RDONLY": Int, OpenFlag, 67108864,
    OSearch => "O_SEARCH": Int, OpenFlag, 134217728,
    OWronly => "O_WRONLY": Int, OpenFlag, 268435456,
    OCloexec => "O_CLOEXEC": Int, OpenFlag, 0,
    ORdwr => "O_RDWR": Int, OpenFlag, 335544320,
    OAccmode => "O_ACCMODE": Int, OpenFlag, 503316480,
    ONoctty => "O_NOCTTY": Int, OpenFlag, 0,
    AtFdcwd => "AT_FDCWD": Int, AtDirectory, -2,
    AtEaccess => "AT_EACCESS": Int, AtFlag, 0,
    AtSymlinkNofollow => "AT_SYMLINK_NOFOLLOW": Int, AtFlag, 1,
    AtSymlinkFollow => "AT_SYMLINK_FOLLOW": Int, AtFlag, 2,
    AtRemovedir => "AT_REMOVEDIR": Int, AtFlag, 4,
    Pollin => "POLLIN": Short, PollEvent, 1,
    Pollout => "POLLOUT": Short, PollEvent, 2,
    Pollerr => "POLLERR": Short, PollEvent, 4096,
    Pollhup => "POLLHUP": Short, PollEvent, 8192,
    Pollnval => "POLLNVAL": Short, PollEvent, 16384,
    Pollrdnorm => "POLLRDNORM": Short, PollEvent, 1,
    Pollwrnorm => "POLLWRNORM": Short, PollEvent, 2,
    E2big => "E2BIG": Int, Errno, 1,
    Eacces => "EACCES": Int, Errno, 2,
    Eaddrinuse => "EADDRINUSE": Int, Errno, 3,
    Eaddrnotavail => "EADDRNOTAVAIL": Int, Errno, 4,
    Eafnosupport => "EAFNOSUPPORT": Int, Errno, 5,
    Eagain => "EAGAIN": Int, Errno, 6,
    Ealready => "EALREADY": Int, Errno, 7,
    Ebadf => "EBADF": Int, Errno, 8,
    Ebadmsg => "EBADMSG": Int, Errno, 9,
    Ebusy => "EBUSY": Int, Errno, 10,
    Ecanceled => "ECANCELED": Int, Errno, 11,
    Echild => "ECHILD": Int, Errno, 12,
    Econnaborted => "ECONNABORTED": Int, Errno, 13,
    Econnrefused => "ECONNREFUSED": Int, Errno, 14,
    Econnreset => "ECONNRESET": Int, Errno, 15,
    Edeadlk => "EDEADLK": Int, Errno, 16,
    Edestaddrreq => "EDESTADDRREQ": Int, Errno, 17,
    Edom => "EDOM": Int, Errno, 18,
    Edquot => "EDQUOT": Int, Errno, 19,
    Eexist => "EEXIST": Int, Errno, 20,
    Efault => "EFAULT": Int, Errno, 21,
    Efbig => "EFBIG": Int, Errno, 22,
    Ehostunreach => "EHOSTUNREACH": Int, Errno, 23,
    Eidrm => "EIDRM": Int, Errno, 24,
    Eilseq => "EILSEQ": Int, Errno, 25,
    Einprogress => "EINPROGRESS": Int, Errno, 26,
    Eintr => "EINTR": Int, Errno, 27,
    Einval => "EINVAL": Int, Errno, 28,
    Eio => "EIO": Int, Errno, 29,
    Eisconn => "EISCONN": Int, Errno, 30,
    Eisdir => "EISDIR": Int, Errno, 31,
    Eloop => "ELOOP": Int, Errno, 32,
    Emfile => "EMFILE": Int, Errno, 33,
    Emlink => "EMLINK": Int, Errno, 34,
    Emsgsize => "EMSGSIZE": Int, Errno, 35,
    Emultihop => "EMULTIHOP": Int, Errno, 36,
    Enametoolong => "ENAMETOOLONG": Int, Errno, 37,
    Enetdown => "ENETDOWN": Int, Errno, 38,
    Enetreset => "ENETRESET": Int, Errno, 39,
    Enetunreach => "ENETUNREACH": Int, Errno, 40,
    Enfile => "ENFILE": Int, Errno, 41,
    Enobufs => "ENOBUFS": Int, Errno, 42,
    Enodev => "ENODEV": Int, Errno, 43,
    Enoent => "ENOENT": Int, Errno, 44,
    Enoexec => "ENOEXEC": Int, Errno, 45,
    Enolck => "ENOLCK": Int, Errno, 46,
    Enolink => "ENOLINK": Int, Errno, 47,
    Enomem => "ENOMEM": Int, Errno, 48,
    Enomsg => "ENOMSG": Int, Errno, 49,
    Enoprotoopt => "ENOPROTOOPT": Int, Errno, 50,
    Enospc => "ENOSPC": Int, Errno, 51,
    Enosys => "ENOSYS": Int, Errno, 52,
    Enotconn => "ENOTCONN": Int, Errno, 53,
    Enotdir => "ENOTDIR": Int, Errno, 54,
    Enotempty => "ENOTEMPTY": Int, Errno, 55,
    Enotrecoverable => "ENOTRECOVERABLE": Int, Errno, 56,
    Enotsock => "ENOTSOCK": Int, Errno, 57,
    Enotsup => "ENOTSUP": Int, Errno, 58,
    Enotty => "ENOTTY": Int, Errno, 59,
    Enxio => "ENXIO": Int, Errno, 60,
    Eoverflow => "EOVERFLOW": Int, Errno, 61,
    Eownerdead => "EOWNERDEAD": Int, Errno, 62,
    Eperm => "EPERM": Int, Errno, 63,
    Epipe => "EPIPE": Int, Errno, 64,
    Eproto => "EPROTO": Int, Errno, 65,
    Eprotonosupport => "EPROTONOSUPPORT": Int, Errno, 66,
    Eprototype => "EPROTOTYPE": Int, Errno, 67,
    Erofs => "EROFS": Int, Errno, 69,
    Espipe => "ESPIPE": Int, Errno, 70,
    Esrch => "ESRCH": Int, Errno, 71,
    Estale => "ESTALE": Int, Errno, 72,
    Etimedout => "ETIMEDOUT": Int, Errno, 73,
    Etxtbsy => "ETXTBSY": Int, Errno, 74,
    Exdev => "EXDEV": Int, Errno, 75,
    Enotcapable => "ENOTCAPABLE": Int, Errno, 76,
    Eopnotsupp => "EOPNOTSUPP": Int, Errno, 58,
    Ewouldblock => "EWOULDBLOCK": Int, Errno, 6,
    SockCloexec => "SOCK_CLOEXEC": Int, SocketFlag, 8192,
    SockNonblock => "SOCK_NONBLOCK": Int, SocketFlag, 16384,
    SolSocket => "SOL_SOCKET": Int, Level, 2147483647,
    SoType => "SO_TYPE": Int, SocketOption, 3,
    ShutRd => "SHUT_RD": Int, Shutdown, 1,
    ShutWr => "SHUT_WR": Int, Shutdown, 2,
    ShutRdwr => "SHUT_RDWR": Int, Shutdown, 3,
    MsgNosignal => "MSG_NOSIGNAL": Int, MessageFlag, 16384,
    MsgPeek => "MSG_PEEK": Int, MessageFlag, 2,
    SoReuseaddr => "SO_REUSEADDR": Int, SocketOption, 2,
    SoError => "SO_ERROR": Int, SocketOption, 4,
    SoBroadcast => "SO_BROADCAST": Int, SocketOption, 6,
    SoSndbuf => "SO_SNDBUF": Int, SocketOption, 7,
    SoRcvbuf => "SO_RCVBUF": Int, SocketOption, 8,
    SoKeepalive => "SO_KEEPALIVE": Int, SocketOption, 9,
    SoLinger => "SO_LINGER": Int, SocketOption, 13,
    SoAcceptconn => "SO_ACCEPTCONN": Int, SocketOption, 30,
    SoProtocol => "SO_PROTOCOL": Int, SocketOption, 38,
    SoDomain => "SO_DOMAIN": Int, SocketOption, 39,
    SoRcvtimeo => "SO_RCVTIMEO": Int, SocketOption, 66,
    SoSndtimeo => "SO_SNDTIMEO": Int, SocketOption, 67,
    SockDgram => "SOCK_DGRAM": Int, SocketType, 5,
    SockStream => "SOCK_STREAM": Int, SocketType, 6,
    AfUnspec => "AF_UNSPEC": Int, AddressFamily, 0,
    AfInet => "AF_INET": Int, AddressFamily, 1,
    AfInet6 => "AF_INET6": Int, AddressFamily, 2,
    AfUnix => "AF_UNIX": Int, AddressFamily, 3,
    IpprotoIp => "IPPROTO_IP": Int, Level, 0,
    IpprotoTcp => "IPPROTO_TCP": Int, Level, 6,
    IpprotoUdp => "IPPROTO_UDP": Int, Level, 17,
    IpprotoIpv6 => "IPPROTO_IPV6": Int, Level, 41,
    IpTtl => "IP_TTL": Int, IpOption, 2,
    IpMulticastTtl => "IP_MULTICAST_TTL": Int, IpOption, 33,
    IpMulticastLoop => "IP_MULTICAST_LOOP": Int, IpOption, 34,
    IpAddMembership => "IP_ADD_MEMBERSHIP": Int, IpOption, 35,
    IpDropMembership => "IP_DROP_MEMBERSHIP": Int, IpOption, 36,
    Ipv6UnicastHops => "IPV6_UNICAST_HOPS": Int, Ipv6Option, 16,
    Ipv6MulticastHops => "IPV6_MULTICAST_HOPS": Int, Ipv6Option, 18,
    Ipv6MulticastLoop => "IPV6_MULTICAST_LOOP": Int, Ipv6Option, 19,
    Ipv6JoinGroup => "IPV6_JOIN_GROUP": Int, Ipv6Option, 20,
    Ipv6LeaveGroup => "IPV6_LEAVE_GROUP": Int, Ipv6Option, 21,
    Ipv6V6only => "IPV6_V6ONLY": Int, Ipv6Option, 26,
    Ipv6AddMembership => "IPV6_ADD_MEMBERSHIP": Int, Ipv6Option, 20,
    Ipv6DropMembership => "IPV6_DROP_MEMBERSHIP": Int, Ipv6Option, 21,
    TcpNodelay => "TCP_NODELAY": Int, TcpOption, 1,
    TcpKeepidle => "TCP_KEEPIDLE": Int, TcpOption, 4,
    TcpKeepintvl => "TCP_KEEPINTVL": Int, TcpOption, 5,
    TcpKeepcnt => "TCP_KEEPCNT": Int, TcpOption, 6,
    EaiBadflags => "EAI_BADFLAGS": Int, AddressInfoError, -1,
    EaiNoname => "EAI_NONAME": Int, AddressInfoError, -2,
    EaiAgain => "EAI_AGAIN": Int, AddressInfoError, -3,
    EaiFail => "EAI_FAIL": Int, AddressInfoError, -4,
    EaiFamily => "EAI_FAMILY": Int, AddressInfoError, -6,
    EaiSocktype => "EAI_SOCKTYPE": Int, AddressInfoError, -7,
    EaiService => "EAI_SERVICE": Int, AddressInfoError, -8,
    EaiMemory => "EAI_MEMORY": Int, AddressInfoError, -10,
    EaiOverflow => "EAI_OVERFLOW": Int, AddressInfoError, -12,
    EaiSystem => "EAI_SYSTEM": Int, AddressInfoError, -11,
}
