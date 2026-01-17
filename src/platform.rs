pub fn check_supported_os() -> Result<(), String> {
    if std::env::consts::OS != "macos" {
        return Err(format!(
            "This application only supports macOS. Current OS: {}",
            std::env::consts::OS
        ));
    }
    Ok(())
}
