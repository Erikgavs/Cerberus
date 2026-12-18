mod checks;
mod model;

fn main() {
    match checks::updates::collect_updates() {
        Ok(scan) => {
            println!("Running kernel: {}", scan.kernel.running_release);

            if scan.kernel.installed_kernels.is_empty() {
                println!("No installed kernel packages were detected.");
            } else {
                println!("Installed kernel packages:");
                for kernel in &scan.kernel.installed_kernels {
                    println!(
                        "  {} {} ({:?})",
                        kernel.package_name, kernel.version, kernel.family
                    );
                }
            }

            if let Some(error) = scan.update_error.as_deref() {
                eprintln!("Update check incomplete: {error}");
                std::process::exit(1);
            }

            if scan.updates.is_empty() {
                println!("There are no updates");
            } else {
                println!("Available updates:");

                for update in &scan.updates {
                    println!(
                        "{}: {} -> {}",
                        update.name, update.installed_version, update.available_version
                    );
                }
            }
        }
        Err(error) => {
            eprintln!("An error occurred while searching for updates: {error}");
            std::process::exit(1);
        }
    }
}
