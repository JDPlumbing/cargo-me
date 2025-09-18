use clap::{Parser, Subcommand};
use dirs::home_dir;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

/// This is the top-level cargo wrapper so that
/// `cargo me ...` works (instead of only `cargo-me ...`)
#[derive(Parser)]
#[command(name = "cargo", bin_name = "cargo")]
enum Cargo {
    /// Manage your Rust profile
    Me(Cli),
}

#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Show current profile
    Show,
    /// Set a key/value in your profile
    Set { key: String, value: String },
    /// Initialize a new profile file with placeholders
    Init,
    /// Open the profile file in $EDITOR
    Edit,
}


#[derive(Serialize, Deserialize, Default)]
struct Profile {
    name: Option<String>,
    email: Option<String>,
    github: Option<String>,
    license: Option<String>,
    organization: Option<String>,
}

impl Profile {
    fn path() -> PathBuf {
        home_dir().unwrap().join(".cargo-me.toml")
    }

    fn load() -> Self {
        let path = Self::path();
        if path.exists() {
            let contents = fs::read_to_string(&path).unwrap();
            toml::from_str(&contents).unwrap_or_default()
        } else {
            Profile::default()
        }
    }

    fn save(&self) {
        let contents = toml::to_string_pretty(self).unwrap();
        fs::write(Self::path(), contents).unwrap();
    }
}

fn main() {
    match Cargo::parse() {
        Cargo::Me(cli) => {
            let mut profile = Profile::load();

            match cli.command {
                Commands::Show => {
                    println!("{}", toml::to_string_pretty(&profile).unwrap());
                }
                Commands::Set { key, value } => {
                    match key.as_str() {
                        "name" => profile.name = Some(value),
                        "email" => profile.email = Some(value),
                        "github" => profile.github = Some(value),
                        "license" => profile.license = Some(value),
                        "organization" => profile.organization = Some(value),
                        _ => {
                            eprintln!("Unknown key: {}", key);
                            return;
                        }
                    }
                    profile.save();
                    println!("Updated profile: {}", key);
                }
                Commands::Init => {
                    if Profile::path().exists() {
                        println!("Profile already exists at {:?}", Profile::path());
                    } else {
                        let mut profile = Profile::default();
                        profile.name = Some("Your Name".into());
                        profile.email = Some("you@example.com".into());
                        profile.github = Some("your-github-handle".into());
                        profile.license = Some("MIT".into());
                        profile.organization = Some("Your Org".into());
                        profile.save();
                        println!("Initialized new profile at {:?}", Profile::path());
                    }
                }
                Commands::Edit => {
                    let path = Profile::path();
                    let editor = std::env::var("EDITOR").unwrap_or_else(|_| "nano".to_string());

                    let status = std::process::Command::new(editor)
                        .arg(&path)
                        .status()
                        .expect("failed to open editor");

                    if !status.success() {
                        eprintln!("Editor exited with status: {:?}", status.code());
                    }
                }

            }
        }
    }
}
