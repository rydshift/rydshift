// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlError {
    /// `Foundation.URLError.timedOut`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "timedOut"))]
    pub fn timed_out(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.unsupportedURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unsupportedURL"))]
    pub fn unsupported_url(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.cannotFindHost`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cannotFindHost"))]
    pub fn cannot_find_host(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.cannotConnectToHost`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cannotConnectToHost")
    )]
    pub fn cannot_connect_to_host(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.networkConnectionLost`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "networkConnectionLost")
    )]
    pub fn network_connection_lost(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.dnsLookupFailed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dnsLookupFailed"))]
    pub fn dns_lookup_failed(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.httpTooManyRedirects`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "httpTooManyRedirects")
    )]
    pub fn http_too_many_redirects(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.resourceUnavailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "resourceUnavailable")
    )]
    pub fn resource_unavailable(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.notConnectedToInternet`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "notConnectedToInternet")
    )]
    pub fn not_connected_to_internet(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.redirectToNonExistentLocation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "redirectToNonExistentLocation")
    )]
    pub fn redirect_to_non_existent_location(platform: Platform) -> UrlErrorCode {
        platform.never()
    }
}

impl UrlError {
    /// `Foundation.URLError.badServerResponse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "badServerResponse"))]
    pub fn bad_server_response(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.userCancelledAuthentication`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userCancelledAuthentication")
    )]
    pub fn user_cancelled_authentication(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.userAuthenticationRequired`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userAuthenticationRequired")
    )]
    pub fn user_authentication_required(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.zeroByteResource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zeroByteResource"))]
    pub fn zero_byte_resource(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.cannotDecodeRawData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cannotDecodeRawData")
    )]
    pub fn cannot_decode_raw_data(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.cannotDecodeContentData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cannotDecodeContentData")
    )]
    pub fn cannot_decode_content_data(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.cannotParseResponse`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cannotParseResponse")
    )]
    pub fn cannot_parse_response(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.appTransportSecurityRequiresSecureConnection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "appTransportSecurityRequiresSecureConnection")
    )]
    pub fn app_transport_security_requires_secure_connection(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.fileDoesNotExist`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileDoesNotExist"))]
    pub fn file_does_not_exist(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.fileIsDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileIsDirectory"))]
    pub fn file_is_directory(platform: Platform) -> UrlErrorCode {
        platform.never()
    }
}

impl UrlError {
    /// `Foundation.URLError.noPermissionsToReadFile`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "noPermissionsToReadFile")
    )]
    pub fn no_permissions_to_read_file(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.dataLengthExceedsMaximum`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "dataLengthExceedsMaximum")
    )]
    pub fn data_length_exceeds_maximum(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.secureConnectionFailed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "secureConnectionFailed")
    )]
    pub fn secure_connection_failed(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.serverCertificateHasBadDate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serverCertificateHasBadDate")
    )]
    pub fn server_certificate_has_bad_date(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.serverCertificateUntrusted`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serverCertificateUntrusted")
    )]
    pub fn server_certificate_untrusted(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.serverCertificateHasUnknownRoot`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serverCertificateHasUnknownRoot")
    )]
    pub fn server_certificate_has_unknown_root(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.serverCertificateNotYetValid`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serverCertificateNotYetValid")
    )]
    pub fn server_certificate_not_yet_valid(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.clientCertificateRejected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "clientCertificateRejected")
    )]
    pub fn client_certificate_rejected(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.clientCertificateRequired`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "clientCertificateRequired")
    )]
    pub fn client_certificate_required(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.cannotLoadFromNetwork`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cannotLoadFromNetwork")
    )]
    pub fn cannot_load_from_network(platform: Platform) -> UrlErrorCode {
        platform.never()
    }
}
