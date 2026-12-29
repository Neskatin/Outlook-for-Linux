use url::Url;

const INTERNAL_HOSTS: &[&str] = &[
    "outlook.cloud.microsoft",
    "outlook.office.com",
    "outlook.office365.com",
    "login.microsoftonline.com",
    "login.live.com",
    "account.microsoft.com",
];

const INTERNAL_DOMAIN_SUFFIXES: &[&str] = &[
    ".microsoft.com",
    ".microsoftonline.com",
    ".office.com",
    ".office365.com",
];

const OUTLOOK_HOSTS: &[&str] = &[
    "outlook.cloud.microsoft",
    "outlook.office.com",
    "outlook.office365.com",
];

pub(crate) fn is_internal(url: &Url) -> bool {
    let Some(host) = url.host_str() else {
        return false;
    };

    url.scheme() == "https"
        && (INTERNAL_HOSTS.contains(&host)
            || INTERNAL_DOMAIN_SUFFIXES
                .iter()
                .any(|suffix| host.ends_with(suffix)))
}

pub(crate) fn is_allowed_in_app_window(url: &Url) -> bool {
    is_internal(url) || (url.scheme() == "about" && url.path() == "blank")
}

/// Applies a top-level navigation policy to a URI reported by WebKit.
/// Unparseable URIs are rejected.
pub(crate) fn permits_uri(policy: fn(&Url) -> bool, uri: &str) -> bool {
    Url::parse(uri).is_ok_and(|url| policy(&url))
}

pub(crate) fn is_outlook(url: &Url) -> bool {
    url.scheme() == "https"
        && url
            .host_str()
            .is_some_and(|host| OUTLOOK_HOSTS.contains(&host))
}

#[cfg(test)]
mod tests {
    use super::{is_allowed_in_app_window, is_internal, is_outlook, permits_uri};
    use url::Url;

    #[test]
    fn permits_required_microsoft_origins() {
        for value in [
            "https://outlook.cloud.microsoft/mail/",
            "https://login.microsoftonline.com/common/oauth2/",
            "https://outlook.office.com/mail/",
        ] {
            assert!(is_internal(&Url::parse(value).unwrap()), "{value}");
        }
    }

    #[test]
    fn rejects_non_https_and_unrelated_origins() {
        for value in [
            "http://outlook.cloud.microsoft/",
            "https://example.com/",
            "https://microsoft.com.example.com/",
        ] {
            assert!(!is_internal(&Url::parse(value).unwrap()), "{value}");
        }
    }

    #[test]
    fn permits_blank_document_only_for_app_windows() {
        let blank = Url::parse("about:blank").unwrap();

        assert!(is_allowed_in_app_window(&blank));
        assert!(!is_internal(&blank));
        assert!(!is_allowed_in_app_window(
            &Url::parse("about:srcdoc").unwrap()
        ));
    }

    #[test]
    fn limits_notification_permission_to_outlook_origins() {
        for value in [
            "https://outlook.cloud.microsoft/mail/",
            "https://outlook.office.com/calendar/",
            "https://outlook.office365.com/mail/",
        ] {
            assert!(is_outlook(&Url::parse(value).unwrap()), "{value}");
        }

        for value in [
            "https://login.microsoftonline.com/",
            "https://teams.microsoft.com/",
            "http://outlook.cloud.microsoft/",
        ] {
            assert!(!is_outlook(&Url::parse(value).unwrap()), "{value}");
        }
    }

    #[test]
    fn applies_policy_to_webkit_uris() {
        assert!(permits_uri(
            is_internal,
            "https://outlook.cloud.microsoft/mail/"
        ));
        assert!(permits_uri(is_allowed_in_app_window, "about:blank"));

        for value in [
            "",
            "not a url",
            "about:blank",
            "http://outlook.cloud.microsoft/",
            "https://addin.example.com/taskpane.html",
            "https://outlook.cloud.microsoft.example.com/",
        ] {
            assert!(!permits_uri(is_internal, value), "{value}");
        }
    }
}
