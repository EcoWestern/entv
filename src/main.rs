use clap::{Parser, Subcommand};
use std::env;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;

#[derive(Parser)]
#[command(name = "entv")]
#[command(version)] // Pulls version from Cargo.toml automatically
#[command(about = "EcoWestern eNative Framework CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Create a new eNative application
    New {
        /// The name of your app
        name: String,
    },
    /// Run the current eNative application
    Run,
    /// Add an eNative plugin (e.g., entv add camera)
    Add {
        plugin: String,
    },
}

fn main() {
    let cli = Cli::parse();

    let result = match &cli.command {
        Commands::New { name } => create_new_app(name),
        Commands::Run => run_app(),
        Commands::Add { plugin } => add_plugin(plugin),
    };

    if let Err(e) = result {
        eprintln!("❌ Error: {}", e);
        std::process::exit(1);
    }
}

fn create_new_app(name: &str) -> Result<(), Box<dyn Error>> {
    // Basic validation of the name
    if name.is_empty() || name.contains(' ') {
        return Err("Project name cannot be empty or contain spaces.".into());
    }

    println!("🚀 Bootstrapping new eNative app: {}", name);

    let current_dir = env::current_dir()?;
    let app_dir = current_dir.join(name);

    if app_dir.exists() {
        return Err(format!("Directory '{}' already exists!", name).into());
    }

    // 1. Create directory structure
    fs::create_dir_all(app_dir.join("src"))
        .map_err(|e| format!("Failed to create project directories: {}", e))?;

    // 2. Write Cargo.toml
    // Note: We use version "0.1.0" here for compatibility with published crates.
    // If you are doing local development on the SDK, you can temporarily 
    // change this to { path = \"../../sdk\" }
    let cargo_toml = format!(r#"[package]
name = "{}"
version = "0.1.0"
edition = "2024"

[dependencies]
enative = "0.1.0"
"#, name);

    fs::write(app_dir.join("Cargo.toml"), &cargo_toml)
        .map_err(|e| format!("Failed to write Cargo.toml: {}", e))?;

    // 3. Write main.rs template
    let main_rs = r#"use enative::prelude::*;

struct MyApp;

impl App for MyApp {
    type Message = ();
    type State = ();

    fn init() -> (Self::State, Command<Self::Message>) {
        ((), Command::none())
    }

    fn update(_state: &mut Self::State, _message: Self::Message) -> Command<Self::Message> {
        Command::none()
    }

    fn view(_state: &Self::State) -> Element<'_, Self::Message> {
        container(text("Hello from eNative!").size(40))
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .style(|_theme| container::background(MATE_DARK))
            .into()
    }

    fn title() -> String {
        "eNative App".into()
    }
}

fn main() -> enative::Result {
    enative::run::<MyApp>()
}
"#;
    fs::write(app_dir.join("src/main.rs"), main_rs)
        .map_err(|e| format!("Failed to write src/main.rs: {}", e))?;

    // 4. Initialize Git repository
    println!("🔧 Initializing git repository...");
    let git_status = Command::new("git")
        .current_dir(&app_dir)
        .arg("init")
        .status();

    // Create a basic .gitignore (always nice to have)
    let gitignore = "/target\nCargo.lock\n**/*.rs.bk\n.DS_Store";
    let _ = fs::write(app_dir.join(".gitignore"), gitignore);

    if !git_status.is_ok() {
        println!("⚠️  Warning: Failed to initialize git repository. Is git installed?");
    }

    println!("✅ App '{}' created successfully. Run `cd {}` then `entv run`.", name, name);
    Ok(())
}

fn run_app() -> Result<(), Box<dyn Error>> {
    // Check if we are in a cargo project
    if !Path::new("Cargo.toml").exists() {
        return Err("No Cargo.toml found. Are you in an eNative project directory?".into());
    }

    println!("⚙️  Compiling for MatePC...");
    let status = Command::new("cargo")
        .arg("run")
        .status()
        .map_err(|e| format!("Failed to invoke cargo: {}", e))?;

    if !status.success() {
        return Err("Engine failed to start or crashed during execution.".into());
    }

    Ok(())
}

fn add_plugin(plugin: &str) -> Result<(), Box<dyn Error>> {
    if !Path::new("Cargo.toml").exists() {
        return Err("No Cargo.toml found. Are you in an eNative project directory?".into());
    }

    let full_plugin_name = format!("enative_{}", plugin);
    println!("📦 Installing {}...", full_plugin_name);

    let status = Command::new("cargo")
        .args(["add", &full_plugin_name])
        .status()
        .map_err(|e| format!("Failed to invoke cargo add: {}", e))?;

    if status.success() {
        println!("✅ Plugin '{}' added successfully.", full_plugin_name);
        Ok(())
    } else {
        Err(format!("Failed to add plugin '{}'. Is it a valid crate?", full_plugin_name).into())
    }
}