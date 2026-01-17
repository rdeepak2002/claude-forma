use std::process::Command;

pub struct WindowInfo {
    pub app_name: String,
    pub title: String,
    pub size: (i32, i32),
}

pub fn get_window_info() -> Result<WindowInfo, String> {
    let script = r#"
        tell application "System Events"
            set frontApp to first application process whose frontmost is true
            set frontAppName to name of frontApp
            set win to window 1 of frontApp
            set winTitle to name of win
            set winSize to size of win
            return frontAppName & "|||" & winTitle & "|||" & (item 1 of winSize) & "|||" & (item 2 of winSize)
        end tell
    "#;

    let output = Command::new("osascript")
        .arg("-e")
        .arg(script)
        .output()
        .map_err(|e| format!("Failed to execute AppleScript: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "AppleScript error: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let result = String::from_utf8_lossy(&output.stdout);
    let parts: Vec<&str> = result.trim().split("|||").collect();

    if parts.len() != 4 {
        return Err("Could not parse window info".to_string());
    }

    Ok(WindowInfo {
        app_name: parts[0].to_string(),
        title: parts[1].to_string(),
        size: (
            parts[2].parse().map_err(|_| "Invalid width")?,
            parts[3].parse().map_err(|_| "Invalid height")?,
        ),
    })
}

pub fn bring_window_to_focus(window: &WindowInfo) -> Result<(), String> {
    // Extract a stable portion of the title (first 30 chars, avoiding dynamic parts)
    let title_prefix: String = window
        .title
        .chars()
        .take(30)
        .filter(|&c| c != '"' && c != '\\')
        .collect();

    // Multi-criteria matching: size + partial title, with fallbacks
    let script = format!(
        r#"
        tell application "System Events"
            tell process "{app}"
                set frontmost to true
                set targetW to {w}
                set targetH to {h}
                set targetTitle to "{title}"

                -- First pass: match by size AND partial title
                repeat with win in windows
                    set winSize to size of win
                    set winW to item 1 of winSize
                    set winH to item 2 of winSize
                    set winTitle to name of win
                    if (winW = targetW) and (winH = targetH) and (winTitle contains targetTitle) then
                        perform action "AXRaise" of win
                        return "found:exact"
                    end if
                end repeat

                -- Second pass: match by size only
                repeat with win in windows
                    set winSize to size of win
                    set winW to item 1 of winSize
                    set winH to item 2 of winSize
                    if (winW = targetW) and (winH = targetH) then
                        perform action "AXRaise" of win
                        return "found:size"
                    end if
                end repeat

                -- Third pass: match by partial title only
                repeat with win in windows
                    set winTitle to name of win
                    if winTitle contains targetTitle then
                        perform action "AXRaise" of win
                        return "found:title"
                    end if
                end repeat

                -- Fallback: just raise the first window
                if (count of windows) > 0 then
                    perform action "AXRaise" of window 1
                    return "found:fallback"
                end if

                return "not found"
            end tell
        end tell
        "#,
        app = window.app_name,
        w = window.size.0,
        h = window.size.1,
        title = title_prefix
    );

    let output = Command::new("osascript")
        .arg("-e")
        .arg(&script)
        .output()
        .map_err(|e| format!("Failed to execute AppleScript: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "AppleScript error: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let result = String::from_utf8_lossy(&output.stdout);
    let trimmed = result.trim();

    if trimmed == "not found" {
        return Err("No windows found for this application".to_string());
    }

    Ok(())
}
