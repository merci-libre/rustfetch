use super::defaults::configuration::XDG_CONFIG_DIRECTORY;
use std::{env, fs, path::PathBuf};

#[cfg(target_family = "windows")]
pub fn get_config_directory_path() -> Result<String, &'static str> {
    // try and find get the user's home directory.
    let find_home_dir = match env::home_dir() {
        Some(v) => v,
        None => return Err("Cannot determine path to the user's home directory."),
    }
    .into_os_string();
    let home = match find_home_dir.into_string() {
        Ok(v) => v,
        Err(_) => return Err("Could not convert some characters into valid Unicode."),
    };
    Ok(format!("{home}\\{XDG_CONFIG_DIRECTORY}"))
}
#[cfg(target_family = "unix")]
pub fn get_config_directory_path() -> Result<String, &'static str> {
    //! returns the string for the user's configuration directory
    // try and find get the user's home directory.
    let find_home_dir = match env::home_dir() {
        Some(v) => v,
        None => return Err("Cannot determine path to the user's home directory."),
    }
    .into_os_string();
    let home = match find_home_dir.into_string() {
        Ok(v) => v,
        Err(_) => return Err("Could not convert some characters into valid Unicode."),
    };
    Ok(format!("{home}/{XDG_CONFIG_DIRECTORY}"))
}
#[cfg(target_family = "windows")]
pub fn make_config_directory() -> Result<(), &'static str> {
    let config_directory: PathBuf = get_config_directory_path()?.into();
    const RETURN_ERROR: &str = "Failed to create the directory.";
    let dir_exists: bool = match config_directory.try_exists() {
        Ok(v) => v,
        Err(e) => {
            eprintln!(
                "Error in trying to check if the config directory exists (potential TOCTOU):\n{e}",
            );
            return Err(RETURN_ERROR);
        }
    };
    if dir_exists {
        eprintln!(
            "attempted to create:\n`{}`\n which already exists.",
            config_directory.to_string_lossy()
        );
        return Err(RETURN_ERROR);
    }

    match fs::create_dir(&config_directory) {
        Ok(_) => (),
        Err(e) => {
            eprintln!(
                "failed in creating: {} {e}",
                config_directory.to_string_lossy()
            );
            return Err(RETURN_ERROR);
        }
    }
    Ok(())
}

#[cfg(target_family = "unix")]
pub fn make_config_directory() -> Result<(), &'static str> {
    let config_directory: PathBuf = get_config_directory_path()?.into();
    const RETURN_ERROR: &str = "Failed to create the directory.";
    let dir_exists: bool = match config_directory.try_exists() {
        Ok(v) => v,
        Err(e) => {
            eprintln!(
                "Error in trying to check if the config directory exists (potential TOCTOU):\n{e}",
            );
            return Err(RETURN_ERROR);
        }
    };
    if dir_exists {
        eprintln!(
            "attempted to create:\n`{}`\n which already exists.",
            config_directory.to_string_lossy()
        );
        return Err(RETURN_ERROR);
    }

    match fs::create_dir(config_directory) {
        Ok(_) => (),
        Err(e) => {
            eprintln!("Error in trying to create the directory:\n{e}");
            return Err(RETURN_ERROR);
        }
    }
    Ok(())
}
