pub fn uptime_format(t: u64) -> String {
    let (d, h, m, s) = (t / 86_400, (t % 86_400) / 3_600, (t % 3_600) / 60, t % 60);
    let mut parts = Vec::new();
    if d > 0 {
        parts.push(format!("{d}d"));
    }
    if h > 0 {
        parts.push(format!("{h}h"));
    }
    if m > 0 {
        parts.push(format!("{m}m"));
    }
    if s > 0 || parts.is_empty() {
        parts.push(format!("{s}s"));
    }
    parts.join(" ")
}
