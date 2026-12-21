use crate::checks::kernel::collect_kernel_info;
use crate::model::{PackageUpdate, SystemScan};
use alpm::LogLevel;
use alpm_utils::{alpm_with_conf, config::Config};
use std::cell::RefCell;
use std::fs;
use std::os::unix::fs::symlink;
use std::path::PathBuf;
use std::rc::Rc;
use tempfile::tempdir;

// Ok contains the update list; Err contains an error message
pub fn collect_updates() -> Result<SystemScan, String> {
    // `mut` allows db_path and log_file to be modified later
    // Config::new reads pacman's effective configuration, including repositories and signatures
    let mut config =
        Config::new().map_err(|err| format!("Error while reading pacman configuration: {err}"))?;

    // Use the current user for downloads into its private temporary directory
    config.download_user = None;

    // map_err converts the original error to String; `?` returns it immediately if it fails

    // PathBuf builds a filesystem path; join adds the "local" subdirectory
    let installed_db = PathBuf::from(&config.db_path).join("local");

    // is_dir checks whether the path is a directory; `!` negates the result
    // Without the local database, installed versions cannot be compared
    if !installed_db.is_dir() {
        // return immediately exits the function with Err
        return Err(format!(
            "Pacman local database was not found at {}",
            installed_db.display()
        ));
    }

    // tempdir creates a unique directory that is automatically removed when the function exits
    let temp_dir =
        tempdir().map_err(|err| format!("Error while creating temporary database: {err}"))?;
    // path gets that directory's path; join adds the name of our temporary database
    let temp_db = temp_dir.path().join("pacman");

    // Create the path where libalpm will store repository databases
    fs::create_dir_all(&temp_db)
        .map_err(|err| format!("Error while preparing temporary database: {err}"))?;

    // Link temp_db/local to the real database so libalpm can read it without copying it
    // Repository sync databases will be written inside temp_db
    symlink(&installed_db, temp_db.join("local"))
        .map_err(|err| format!("Error while linking pacman's local database: {err}"))?;

    // Point pacman's DBPath at the temporary directory for synchronized databases
    // Also prevent writes to the system pacman log
    config.db_path = format!("{}/", temp_db.display());
    config.log_file = "/dev/null".to_owned();
    // Let libalpm write downloaded repository metadata into the temporary database
    config.disable_sandbox_filesystem = true;

    // alpm_with_conf initializes libalpm with the configured repositories, mirrors, and signature rules
    let mut alpm = alpm_with_conf(&config)
        .map_err(|err| format!("Error while initializing libalpm: {err}"))?;

    // Collect local kernel information using the same libalpm handle
    let kernel = collect_kernel_info(&alpm)?;

    let alpm_errors = Rc::new(RefCell::new(Vec::<String>::new()));
    let captured_errors = Rc::clone(&alpm_errors);
    alpm.set_log_cb((), move |level, message, _| {
        if level.contains(LogLevel::ERROR) {
            captured_errors.borrow_mut().push(message.trim().to_owned());
        }
    });

    // Store repository synchronization failures instead of discarding the kernel scan
    let update_error = if alpm.syncdbs().is_empty() {
        Some("No pacman sync repositories are configured".to_owned())
    } else {
        match alpm.syncdbs_mut().update(false) {
            Ok(_) => None,
            Err(error) => {
                let logged_errors = alpm_errors.borrow();
                let detail = if logged_errors.is_empty() {
                    error.to_string()
                } else {
                    logged_errors.join(" | ")
                };
                Some(format!("Repository synchronization failed: {detail}"))
            }
        }
    };

    let mut updates = Vec::new();

    if update_error.is_none() {
        // Keep a view of the synchronized repositories
        let sync_databases = alpm.syncdbs();

        // localdb().pkgs() iterates over packages installed on the system
        for installed in alpm.localdb().pkgs() {
            // sync_new_version returns Some(package) if a newer version exists, or None
            if let Some(available) = installed.sync_new_version(sync_databases) {
                // Copy the name and versions into Cerberus's PackageUpdate data type
                // to_owned and to_string create Strings that can be stored in PackageUpdate
                updates.push(PackageUpdate {
                    name: installed.name().to_owned(),
                    installed_version: installed.version().to_string(),
                    available_version: available.version().to_string(),
                });
            }
        }
    }

    // Return the kernel scan even when repository synchronization was incomplete
    Ok(SystemScan {
        updates,
        kernel,
        update_error,
    })
}
