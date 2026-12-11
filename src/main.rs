use crate::checks::updates::{self, collect_updates};

mod checks;
mod model;

fn main() {
    match collect_updates() {
        Ok(updates) => {
            if updates.is_empty() {
                println!("There are no updates")
            } else {
                println!("Available updates: ");

                for update in updates {
                    println!(
                        "{}: {} -> {}",
                        update.name, update.installed_version, update.available_version
                    );
                }
            }
        }
        Err(error) => {
            eprintln!("A error ocurred while searching for updates {error}");
            std::process::exit(1)
        }
    }
}
