use std::fmt::Write as _;

/// Formats a byte count into a human-readable string.
///
/// If `si` is true, uses powers of 1000 and SI prefixes (kB, MB, ...);
/// otherwise uses powers of 1024 and binary prefixes (KiB, MiB, ...).
///
/// # Examples
///
/// ```
/// use disk_usage_tui::format_size;
/// assert_eq!(format_size(1536, false), "1.5 KiB");
/// assert_eq!(format_size(1500, true), "1.5 kB");
/// ```
#[must_use]
pub fn format_size(size: u64, si: bool) -> String {
    let (base, labels): (u128, &[&str]) = if si {
        (1000, &["B", "kB", "MB", "GB", "TB", "PB", "EB"])
    } else {
        (1024, &["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB"])
    };

    let total = u128::from(size);
    let mut unit_index = 0usize;
    let mut scale = 1u128;
    while unit_index + 1 < labels.len() && total >= scale * base {
        scale *= base;
        unit_index += 1;
    }

    if unit_index == 0 {
        let unit = labels[0];
        return format!("{size} {unit}");
    }

    // Work in tenths of the selected unit so no floating point is needed.
    let tenths = (total * 10 + scale / 2) / scale;
    let whole = tenths / 10;
    let frac = tenths % 10;
    let value = if frac == 0 {
        format!("{whole}")
    } else {
        format!("{whole}.{frac}")
    };
    let unit = labels[unit_index];
    format!("{value} {unit}")
}

/// Escapes control characters in a string, so terminal escape sequences cannot
/// alter the display.
#[must_use]
pub fn escape_name(name: &str) -> String {
    let mut escaped = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch.is_control() {
            let code = u32::from(ch);
            let _ = write!(escaped, "\\x{code:02x}");
        } else {
            escaped.push(ch);
        }
    }
    escaped
}
