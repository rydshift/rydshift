// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UrlErrorCode {
    /// `Foundation.URLError.Code.dnsLookupFailed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "dnsLookupFailed"))]
    pub fn dns_lookup_failed(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.httpTooManyRedirects`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "httpTooManyRedirects")
    )]
    pub fn http_too_many_redirects(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.resourceUnavailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "resourceUnavailable")
    )]
    pub fn resource_unavailable(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.notConnectedToInternet`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "notConnectedToInternet")
    )]
    pub fn not_connected_to_internet(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.redirectToNonExistentLocation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "redirectToNonExistentLocation")
    )]
    pub fn redirect_to_non_existent_location(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.badServerResponse`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "badServerResponse"))]
    pub fn bad_server_response(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.userCancelledAuthentication`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userCancelledAuthentication")
    )]
    pub fn user_cancelled_authentication(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.userAuthenticationRequired`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userAuthenticationRequired")
    )]
    pub fn user_authentication_required(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.zeroByteResource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "zeroByteResource"))]
    pub fn zero_byte_resource(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.cannotDecodeRawData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cannotDecodeRawData")
    )]
    pub fn cannot_decode_raw_data(platform: Platform) -> UrlErrorCode {
        platform.never()
    }
}

impl UrlErrorCode {
    /// `Foundation.URLError.Code.cannotDecodeContentData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cannotDecodeContentData")
    )]
    pub fn cannot_decode_content_data(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.cannotParseResponse`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cannotParseResponse")
    )]
    pub fn cannot_parse_response(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.appTransportSecurityRequiresSecureConnection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "appTransportSecurityRequiresSecureConnection")
    )]
    pub fn app_transport_security_requires_secure_connection(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.fileDoesNotExist`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileDoesNotExist"))]
    pub fn file_does_not_exist(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.fileIsDirectory`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileIsDirectory"))]
    pub fn file_is_directory(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.noPermissionsToReadFile`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "noPermissionsToReadFile")
    )]
    pub fn no_permissions_to_read_file(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.dataLengthExceedsMaximum`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "dataLengthExceedsMaximum")
    )]
    pub fn data_length_exceeds_maximum(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.secureConnectionFailed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "secureConnectionFailed")
    )]
    pub fn secure_connection_failed(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.serverCertificateHasBadDate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serverCertificateHasBadDate")
    )]
    pub fn server_certificate_has_bad_date(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.serverCertificateUntrusted`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serverCertificateUntrusted")
    )]
    pub fn server_certificate_untrusted(platform: Platform) -> UrlErrorCode {
        platform.never()
    }
}

impl UrlErrorCode {
    /// `Foundation.URLError.Code.serverCertificateHasUnknownRoot`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serverCertificateHasUnknownRoot")
    )]
    pub fn server_certificate_has_unknown_root(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.serverCertificateNotYetValid`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serverCertificateNotYetValid")
    )]
    pub fn server_certificate_not_yet_valid(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.clientCertificateRejected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "clientCertificateRejected")
    )]
    pub fn client_certificate_rejected(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.clientCertificateRequired`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "clientCertificateRequired")
    )]
    pub fn client_certificate_required(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.cannotLoadFromNetwork`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cannotLoadFromNetwork")
    )]
    pub fn cannot_load_from_network(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.cannotCreateFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cannotCreateFile"))]
    pub fn cannot_create_file(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.cannotOpenFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cannotOpenFile"))]
    pub fn cannot_open_file(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.cannotCloseFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cannotCloseFile"))]
    pub fn cannot_close_file(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.cannotWriteToFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cannotWriteToFile"))]
    pub fn cannot_write_to_file(platform: Platform) -> UrlErrorCode {
        platform.never()
    }

    /// `Foundation.URLError.Code.cannotRemoveFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cannotRemoveFile"))]
    pub fn cannot_remove_file(platform: Platform) -> UrlErrorCode {
        platform.never()
    }
}
