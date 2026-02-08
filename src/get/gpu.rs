use crate::get::exec;
use exec::exec;
use std::process::Command;

fn gpu_platform() -> String {
    #[cfg(target_os = "windows")]
    {
        let output = Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "Get-CimInstance Win32_VideoController | Select-Object -ExpandProperty Name",
            ])
            .output();
        if let Ok(out) = output {
            let lines: Vec<String> = String::from_utf8_lossy(&out.stdout)
                .lines()
                .map(|l| l.trim().to_string())
                .collect();
            if let Some(nvidia) = lines.iter().find(|l| l.to_lowercase().contains("nvidia")) {
                nvidia.clone()
            } else {
                lines
                    .first()
                    .cloned()
                    .unwrap_or_else(|| "Unknown GPU".into())
            }
        } else {
            "Unknown GPU".into()
        }
    }
    #[cfg(target_os = "linux")]
    {
        exec("lspci -nn | grep -E 'VGA|3D'")
            .map(|s| {
                s.lines()
                    .next()
                    .map(|l| l.split(':').nth(2).unwrap_or(l).trim().to_string())
                    .unwrap_or_else(|| "Unknown GPU".into())
            })
            .unwrap_or_else(|| "Unknown GPU".into())
    }
    #[cfg(target_os = "macos")]
    {
        exec("system_profiler SPDisplaysDataType | grep 'Chipset Model'")
            .map(|s| {
                s.lines()
                    .next()
                    .map(|l| {
                        l.split(':')
                            .nth(1)
                            .unwrap_or("Unknown GPU")
                            .trim()
                            .to_string()
                    })
                    .unwrap_or_else(|| "Unknown GPU".into())
            })
            .unwrap_or_else(|| "Unknown GPU".into())
    }
}

pub fn get_gpu() -> (String, Option<String>) {
    let gpu_name = gpu_platform();
    #[cfg(any(target_os = "windows", target_os = "linux"))]
    {
        if let Some(out) = exec(
            "nvidia-smi --query-gpu=utilization.gpu,clocks.current.graphics --format=csv,noheader,nounits",
        ) {
            if let Some(line) = out.lines().next() {
                let parts: Vec<&str> = line.split(',').collect();
                if parts.len() == 2 {
                    let usage = parts[0].trim();
                    let clock = parts[1].trim();
                    return (gpu_name, Some(format!("{} MHz | {}%", clock, usage)));
                }
            }
        }
    }
    (gpu_name, None)
}
