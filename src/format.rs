pub fn format_duration(secs: u64) -> String {
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    format!("{:02}:{:02}:{:02}", h, m, s)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn format_test() {
        assert_eq!(format_duration(90), "00:01:30");
        assert_eq!(format_duration(1), "00:00:01");
        assert_eq!(format_duration(0), "00:00:00");
        assert_eq!(format_duration(60), "00:01:00");
        assert_eq!(format_duration(599), "00:09:59");
        assert_eq!(format_duration(9001), "02:30:01");
        assert_eq!(format_duration(86399), "23:59:59");
        assert_eq!(format_duration(86400), "24:00:00");
        assert_eq!(format_duration(3599), "00:59:59");
    }
}
