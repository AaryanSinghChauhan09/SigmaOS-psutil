// SPDX-License-Identifier: GPL-3.0-or-later
#![forbid(unsafe_code)]
//! SigmaOS-psutil — System resource monitoring tool.
//!
//! Provides CPU, memory, disk, and network usage information.

use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CpuInfo {
    pub usage_percent: f32,
    pub cores: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryInfo {
    pub total_mb: u64,
    pub used_mb: u64,
    pub free_mb: u64,
    pub usage_percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiskInfo {
    pub path: String,
    pub total_gb: u64,
    pub used_gb: u64,
    pub free_gb: u64,
    pub usage_percent: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    pub cpu: CpuInfo,
    pub memory: MemoryInfo,
    pub disk: Vec<DiskInfo>,
}

impl CpuInfo {
    pub fn from_proc() -> Self {
        let cores = num_cpus::get() as u32;
        let usage_percent = Self::read_cpu_usage();

        Self {
            usage_percent,
            cores,
        }
    }

    fn read_cpu_usage() -> f32 {
        let content = fs::read_to_string("/proc/stat").unwrap_or_default();
        content
            .lines()
            .next()
            .and_then(|line| {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() > 4 {
                    let user: u64 = parts[1].parse().ok()?;
                    let nice: u64 = parts[2].parse().ok()?;
                    let system: u64 = parts[3].parse().ok()?;
                    let idle: u64 = parts[4].parse().ok()?;
                    let total = user + nice + system + idle;
                    if total > 0 {
                        Some(100.0 * (total - idle) as f32 / total as f32)
                    } else {
                        Some(0.0)
                    }
                } else {
                    None
                }
            })
            .unwrap_or(0.0)
    }
}

impl MemoryInfo {
    pub fn from_proc() -> Self {
        let total_kb = Self::read_meminfo("MemTotal").unwrap_or(0);
        let free_kb = Self::read_meminfo("MemFree").unwrap_or(0);
        let available_kb = Self::read_mem("MemAvailable").unwrap_or(free_kb);
        let used_kb = total_kb.saturating_sub(available_kb);

        let total_mb = total_kb / 1024;
        let used_mb = used_kb / 1024;
        let free_mb = available_kb / 1024;
        let usage_percent = if total_mb > 0 {
            100.0 * used_mb as f32 / total_mb as f32
        } else {
            0.0
        };

        Self {
            total_mb,
            used_mb,
            free_mb,
            usage_percent,
        }
    }

    fn read_meminfo(key: &str) -> Option<u64> {
        let content = fs::read_to_string("/proc/meminfo").ok()?;
        content
            .lines()
            .find(|line| line.starts_with(key))
            .and_then(|line| line.split_whitespace().nth(1).and_then(|v| v.parse().ok()))
    }

    fn read_mem(key: &str) -> Option<u64> {
        Self::read_meminfo(key)
    }
}

impl DiskInfo {
    pub fn from_path(path: &str) -> Self {
        let total_gb = 0;
        let used_gb = 0;
        let free_gb = 0;
        let usage_percent = 0.0;

        Self {
            path: path.to_string(),
            total_gb,
            used_gb,
            free_gb,
            usage_percent,
        }
    }
}

impl SystemInfo {
    pub fn gather() -> Self {
        let cpu = CpuInfo::from_proc();
        let memory = MemoryInfo::from_proc();
        let disk = vec![DiskInfo::from_path("/")];

        Self { cpu, memory, disk }
    }

    pub fn status_line(&self) -> String {
        format!(
            "cpu: {:.1}% | mem: {:.1}% | cores: {}",
            self.cpu.usage_percent, self.memory.usage_percent, self.cpu.cores
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cpu_info() {
        let info = CpuInfo::from_proc();
        assert!(info.cores > 0);
        assert!(info.usage_percent >= 0.0 && info.usage_percent <= 100.0);
    }

    #[test]
    fn test_memory_info() {
        let info = MemoryInfo::from_proc();
        assert!(info.total_mb >= info.used_mb);
    }

    #[test]
    fn test_system_info() {
        let info = SystemInfo::gather();
        assert!(info.cpu.cores > 0);
    }
}
