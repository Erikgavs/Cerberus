use crate::model::DiskSpace;
use std::{path::Path, process::Command, str::Lines};

pub fn disk_info() -> Result<Vec<DiskSpace>, String> {
    // Iterate over the existing root and boot mount points
    let candidates = ["/", "/boot", "/efi", "/boot/efi"];
    let paths: Vec<&str> = candidates
        .into_iter()
        .filter(|path| Path::new(path).exists())
        .collect();

    // command
    let output = Command::new("df")
        .arg("-Pk")
        .args(paths.iter().copied())
        .env("LC_ALL", "C")
        .output()
        .map_err(|error| format!("Could not run df: {error}"))?;

    // df -Pk output check
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = stderr.trim();

        if detail.is_empty() {
            return Err(format!("df exited with {}", output.status));
        }
        return Err(format!("df failed: {detail}"));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut disks = Vec::new();
    let mut seen_mount_points = HashSet::new();

    for line in stdout.lines().skip(1) {
        if line.trim().is_empty() {
            continue;
        }

        let fields: Vec<&str> = line.split_whitespace().collect();
        if fields.len() < 6 {
            return Err(format!("Unexpected output: {line}"));
        }

        let available_kib = fields[3]
            .parse::<u64>()
            .map_err(|error| format!("invalid available space {error}"))?;

        let used_percent = fields[4]
            .trim_end_matches('%')
            .parse::<u8>()
            .map_err(|error| {
                format!("Error while parsing the percentage data of storage {error}")
            })?;

        let mount_point = fields[fields.len() - 1].to_owned();
    }

    Ok(())
}
