use crate::model::PackageUpdate;
use std::process::Command;

pub fn collect_updates() -> Result<Vec<PackageUpdate>, String> {
    // error handling: convert a failure to start pacman into a message.
    let output = Command::new("pacman")
        .args(["-Qu"])
        .output()
        .map_err(|err| format!("Error while executing pacman -Qu: {err}"))?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    if output.status.success() {
        return parse_updates(stdout.as_ref());
    }

    // if there are no updates ->
    // pacman returns code 1 with empty output when there are no updates.
    if output.status.code() == Some(1) && stdout.trim().is_empty() && stderr.trim().is_empty() {
        return Ok(Vec::new());
    }

    // error handling: describe the failure when pacman exits unsuccessfully.
    let detail = if stderr.trim().is_empty() {
        format!("exit status {}", output.status)
    } else {
        stderr.trim().to_owned()
    };

    Err(format!("Error while querying pacman -Qu: {detail}"))
}
// -> Result(Ok, Err) -> Vec or String
fn parse_updates(output: &str) -> Result<Vec<PackageUpdate>, String> {
    let mut updates = Vec::new();

    for (line_number, line) in output.lines().enumerate() {
        // Ignore blank lines.
        if line.trim().is_empty() {
            continue;
        }

        // Expected format: package installed_version -> available_version
        let fields: Vec<&str> = line.split_whitespace().collect();

        if fields.len() != 4 || fields[2] != "->" {
            return Err(format!(
                "Unexpected pacman -Qu output on line {}: {line}",
                line_number + 1
            ));
        }

        // push in PackageUpdate struct format
        updates.push(PackageUpdate {
            name: fields[0].to_owned(),
            installed_version: fields[1].to_owned(),
            available_version: fields[3].to_owned(),
        });
    }

    Ok(updates)
}
