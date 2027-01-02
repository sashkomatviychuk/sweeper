//! Turns bytes into readable text.
//! For example, format folder size in MiB, GiB, etc

const UNITS: [&str; 5] = ["B", "KiB", "MiB", "GiB", "TiB"];

pub fn format_size(bytes: u64) -> String {
    let mut n = bytes as f64;
    let mut steps = 0;

    while n >= 1024.0 && steps < UNITS.len() - 1 {
        n /= 1024.0;
        steps += 1;
    }

    if steps == 0 {
        return format!("{} {}", bytes, UNITS[steps]);
    }

    format!("{:.1} {}", n, UNITS[steps])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_bytes_without_decimals() {
        // check: 0 gives "0 B"
        // check: 1023, the last value before KiB, gives "1023 B"
        assert_eq!(format_size(0), "0 B");
        assert_eq!(format_size(1023), "1023 B");
    }

    #[test]
    fn formats_exact_unit() {
        // check: 1024 gives "1.0 KiB"
        assert_eq!(format_size(1024), "1.0 KiB");
    }

    #[test]
    fn formats_size_with_one_decimal() {
        // check: 1536 gives "1.5 KiB"
        assert_eq!(format_size(1536), "1.5 KiB");
    }

    #[test]
    fn formats_large_size_in_gib() {
        // check: 6_400_073_728 gives "6.0 GiB"
        assert_eq!(format_size(6_400_073_728), "6.0 GiB");
    }

    #[test]
    fn formats_largest_size_in_tib() {
        // check: u64::MAX gives "16777216.0 TiB" and does not panic
        assert_eq!(format_size(u64::MAX), "16777216.0 TiB");
    }
}
