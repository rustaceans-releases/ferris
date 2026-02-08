mod ico;
use ico::render::render;

mod get;
use get::gpu::get_gpu;
use get::version::get_version;
mod fmt;
use fmt::crates::get_cargo_crates;
use fmt::ram::ram_format;
use fmt::ram::usage_bar;
use fmt::uptime::uptime_format;

use colored::*;
use sysinfo::{RefreshKind, System};
use whoami;

fn main() {
    let art = !std::env::args().any(|a| a == "-s");
    let cargo_home = std::env::var("CARGO_HOME").unwrap_or_else(|_| "~/.cargo".into());
    let distro = whoami::distro().unwrap_or_else(|_| "Unknown OS".into());
    let mut sys = System::new_with_specifics(RefreshKind::everything());
    sys.refresh_all();
    let kernel = System::kernel_version().unwrap_or_else(|| "Unknown".into());
    let total_ram = sys.total_memory() / 1024;
    let used_ram = sys.used_memory() / 1024;
    let ram_pct = (used_ram as f64 / total_ram as f64) * 100.0;
    let total_swap = sys.total_swap() / 1024;
    let used_swap = sys.used_swap() / 1024;
    let cpu_model = sys
        .cpus()
        .first()
        .map(|c| c.brand().to_string())
        .unwrap_or_else(|| "Unknown CPU".into());
    let cpu_freq = sys.cpus().first().map(|c| c.frequency()).unwrap_or(0);
    let cpu_usage = sys.cpus().iter().map(|c| c.cpu_usage()).sum::<f32>() / sys.cpus().len() as f32;
    let cores = System::physical_core_count().unwrap_or(0);
    let threads = sys.cpus().len();
    let uptime = uptime_format(System::uptime());
    let processes = sys.processes().len();
    let shell = std::env::var("SHELL").unwrap_or_else(|_| "Unknown".into());
    let term = std::env::var("TERM").unwrap_or_else(|_| "Unknown".into());
    let (gpu_name, gpu_usage) = get_gpu();
    let info = vec![
        "".into(),
        "".into(),
        format!(
            "{}{}{}",
            whoami::username().unwrap().bright_red().bold(),
            "@".bold(),
            whoami::hostname().unwrap().bright_red().bold()
        ),
        "─".repeat(whoami::username().unwrap().len() + whoami::hostname().unwrap().len() + 1),
        format!("{}", ".rust".bright_red()),
        format!(
            "{}{}",
            "├─ rustc version : ".bright_red(),
            get_version("rustc -V")
        ),
        format!(
            "{}{}",
            "└─ rustup version: ".bright_red(),
            get_version("rustup -V")
        ),
        format!("{}", ".cargo".bright_red()),
        format!("{}{}", "├─ home: ".bright_red(), cargo_home),
        format!("{}{}", "├─ version: ".bright_red(), get_version("cargo -V")),
        format!("{}{}", "└─ crates: ".bright_red(), get_cargo_crates()),
        format!("{}", ".host".bright_red()),
        format!("{}{}", "├─ os: ".bright_red(), distro),
        format!("{}{}", "├─ kernel: ".bright_red(), kernel),
        format!("{}{}", "├─ uptime: ".bright_red(), uptime),
        format!(
            "{}[{} |{} cores] threads",
            "├─ cpu: ".bright_red(),
            cores,
            threads
        ),
        format!("{}{}", "├─ cpu model: ".bright_red(), cpu_model),
        format!(
            "{}{} MHz | {:.1}%",
            "├─ cpu usage: ".bright_red(),
            cpu_freq,
            cpu_usage
        ),
        format!("{}{}", "├─ gpu: ".bright_red(), gpu_name),
        if let Some(usage) = gpu_usage {
            format!("{}{}", "├─ gpu usage: ".bright_red(), usage)
        } else {
            "Unknown".into()
        },
        format!(
            "{}[{} |{}] {}",
            "├─ ram: ".bright_red(),
            ram_format(used_ram),
            ram_format(total_ram),
            usage_bar(ram_pct, 10)
        ),
        if total_swap > 0 {
            format!(
                "{}[{} |{}]",
                "└─ swap: ".bright_red(),
                ram_format(used_swap),
                ram_format(total_swap)
            )
        } else {
            format!("{} |{}", "└─ swap: ".bright_red(), ram_format(total_swap))
        },
        format!(
            "{}[shell: {}] | [terminal: {}]",
            ".emulators: ".bright_red(),
            shell.bright_yellow(),
            term.bright_green()
        ),
        format!("{}{}", ".processes: ".bright_red(), processes),
        "".into(),
        format!(
            "{}{}{}{}{}{}{}{}",
            "███".bright_red(),
            "███".bright_yellow(),
            "███".bright_green(),
            "███".bright_cyan(),
            "███".bright_blue(),
            "███".bright_magenta(),
            "███".bright_black(),
            "███".bright_white()
        ),
        format!(
            "{}{}{}{}{}{}{}{}",
            "███".red(),
            "███".yellow(),
            "███".green(),
            "███".cyan(),
            "███".blue(),
            "███".magenta(),
            "███".black(),
            "███".white()
        ),
        "".into(),
    ];
    render(art, &info);
}
