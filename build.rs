use std::env;
use std::fs;
use std::io::ErrorKind;
use std::process::exit;

/// sets the configuration directory. Currently set to comply with XDG standards.
/// (will create the directory inside of $HOME/.config if it doesn't exist.)
const CONFIG_DIRECTORY: &str = ".config/shellrandomgreeter";

const BIN_NAME: &str = env!("CARGO_PKG_NAME");
const VERSION: &str = env!("CARGO_PKG_VERSION");
const AUTHOR: &str = env!("CARGO_PKG_AUTHORS");

fn main() {
    let info = format!("{BIN_NAME} v.{VERSION}");
    let home = match env::home_dir() {
        Some(v) => v,
        None => {
            eprintln!("Failed to build {info}");
            exit(1);
        }
    }
    .into_os_string()
    .into_string()
    .expect("Failed to get the canonical path to the user's home directory.");
    // mkdir shellrandomgreeter if it doesn't exist.
    let absolute_config_path = format!("{home}/{CONFIG_DIRECTORY}");
    match fs::create_dir_all(&absolute_config_path) {
        Ok(()) => (),
        Err(e) => match e.kind() {
            ErrorKind::PermissionDenied => {
                eprintln!(
                    "Lacked permissions to create the directory:\n{}",
                    &absolute_config_path
                );
                exit(1)
            }
            ErrorKind::AlreadyExists => {
                eprintln!("The following path already exists:\n{absolute_config_path}");
                eprintln!("Skipping config directory creation:\n{absolute_config_path}");
            }
            _ => panic!("No other error should have been encountered:\n{e}"),
        },
    }

    eprintln!("building {info} by {AUTHOR}");
    // sets the compiler env.
    println!("cargo::rustc-env=CONFIG_DIRECTORY={}", CONFIG_DIRECTORY);
}
