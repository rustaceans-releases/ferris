use colored::*;

pub fn ram_format(r: u64) -> String {
    let gb = r / 1_048_576;
    let mb = (r % 1_048_576) / 1024;
    let kb = r % 1024;
    format!("{}GB {}MB {}KB", gb, mb, kb)
}

pub fn usage_bar(p: f64, l: usize) -> String {
    let fb = (p / 100.0 * l as f64).round() as usize;
    let fe = l.saturating_sub(fb);
    let bf = "█".repeat(fb);
    let be = "█".repeat(fe).bright_black();
    let cb = if p < 50.0 {
        bf.bright_green()
    } else if p < 75.0 {
        bf.bright_yellow()
    } else {
        bf.bright_red()
    };
    format!("{}{}", cb, be)
}
