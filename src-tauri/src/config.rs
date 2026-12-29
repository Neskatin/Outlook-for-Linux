pub(crate) const APP_NAME: &str = "Outlook for Linux";
pub(crate) const ICON_NAME: &str = "outlook-for-linux";
pub(crate) const MAIN_WINDOW_LABEL: &str = "main";
pub(crate) const OUTLOOK_URL: &str = "https://outlook.cloud.microsoft/";
pub(crate) const OUTLOOK_USER_AGENT: &str = "Mozilla/5.0 (X11; Linux x86_64) \
AppleWebKit/537.36 (KHTML, like Gecko) Chrome/150.0.0.0 Safari/537.36";

#[cfg(test)]
mod tests {
    use super::OUTLOOK_USER_AGENT;

    #[test]
    fn user_agent_identifies_as_a_supported_linux_browser() {
        assert!(OUTLOOK_USER_AGENT.contains("X11; Linux x86_64"));
        assert!(OUTLOOK_USER_AGENT.contains("Chrome/150."));
    }
}
