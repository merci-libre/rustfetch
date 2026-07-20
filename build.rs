use cargo;
use std::env;
use std::fs;

const BIN_NAME: &str = env!("CARGO_PKG_NAME");
const VERSION: &str = env!("CARGO_PKG_VERSION");
const AUTHOR: &str = env!("CARGO_PKG_AUTHORS");

const CONFIG_DIRECTORY: &str = ".config/shellrandomgreeter";

fn main() {
    let info = format!("{BIN_NAME} v.{VERSION}");
    let home = match env::home_dir() {
        Some(v) => v,
        None => {
            eprintln!("Failed to build {info}");
            std::process::exit(1);
        }
    };
    println!("{info}");
    println!("cargo::rustc-env=CONFIG_DIRECTORY={}", CONFIG_DIRECTORY);
}
