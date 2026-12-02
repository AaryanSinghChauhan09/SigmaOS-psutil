// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-psutil CLI

use sigmaos_psutil::SystemInfo;
use std::env;
use std::process::exit;

fn usage() -> ! {
    eprintln!("sigmaos-psutil — SigmaOS system resource monitoring tool");
    eprintln!();
    eprintln!("Usage:");
    eprintln!("  sigmaos-psutil          Show system info");
    eprintln!("  sigmaos-psutil --json   Show system info in JSON format");
    eprintln!("  sigmaos-psutil --cpu    Show CPU info");
    eprintln!("  sigmaos-psutil --mem    Show memory info");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let info = SystemInfo::gather();

    match args.first().map(|s| s.as_str()) {
        Some("--json") => {
            println!("{}", serde_json::to_string_pretty(&info).unwrap());
        }
        Some("--cpu") => {
            println!("CPU Usage: {:.1}%", info.cpu.usage_percent);
            println!("Cores: {}", info.cpu.cores);
        }
        Some("--mem") => {
            println!(
                "Memory: {} MB / {} MB ({:.1}%)",
                info.memory.used_mb, info.memory.total_mb, info.memory.usage_percent
            );
        }
        Some("-h") | Some("--help") | None => {
            println!("{}", info.status_line());
        }
        _ => usage(),
    }
}
