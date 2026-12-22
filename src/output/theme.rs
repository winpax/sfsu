//! Terminal background detection for picking an appropriate syntax theme.

/// Returns `true` if the terminal background is light, `false` if dark.
/// Falls back to `false` (dark) when detection is not possible.
#[must_use]
pub fn is_light_background() -> bool {
    #[cfg(windows)]
    {
        windows_background_luminance().is_some_and(|l| l > 128.0)
    }
    #[cfg(not(windows))]
    {
        unix_background_is_light()
    }
}

#[cfg(windows)]
fn windows_background_luminance() -> Option<f64> {
    use windows::Win32::System::Console::{
        CONSOLE_SCREEN_BUFFER_INFOEX, GetConsoleScreenBufferInfoEx, GetStdHandle,
        STD_OUTPUT_HANDLE,
    };

    unsafe {
        let handle = GetStdHandle(STD_OUTPUT_HANDLE).ok()?;
        if handle.is_invalid() {
            return None;
        }

        let mut info: CONSOLE_SCREEN_BUFFER_INFOEX = std::mem::zeroed();
        info.cbSize = u32::try_from(std::mem::size_of::<CONSOLE_SCREEN_BUFFER_INFOEX>()).ok()?;

        GetConsoleScreenBufferInfoEx(handle, std::ptr::addr_of_mut!(info)).ok()?;

        // wAttributes: bits 0-3 = foreground, bits 4-7 = background (palette index)
        let attrs = info.wAttributes.0;
        let bg_index = ((attrs >> 4) & 0x0F) as usize;
        let colorref = info.ColorTable[bg_index].0;

        let r = f64::from(colorref & 0xFF);
        let g = f64::from((colorref >> 8) & 0xFF);
        let b = f64::from((colorref >> 16) & 0xFF);

        // ITU-R BT.601 relative luminance
        Some(0.299 * r + 0.587 * g + 0.114 * b)
    }
}

#[cfg(not(windows))]
fn unix_background_is_light() -> bool {
    // COLORFGBG is typically "foreground;background" with ANSI color indices.
    // A background of 15 (white) or 7 (light grey) usually means a light terminal.
    std::env::var("COLORFGBG")
        .ok()
        .and_then(|v| v.split(';').last()?.parse::<u8>().ok())
        .is_some_and(|bg| bg == 7 || bg == 15)
}

/// Pick a Catppuccin theme name based on terminal background.
/// Returns "Catppuccin Latte" for light backgrounds, "Catppuccin Mocha" for dark.
#[must_use]
pub fn default_theme_name() -> &'static str {
    if is_light_background() {
        "Catppuccin Latte"
    } else {
        "Catppuccin Mocha"
    }
}
