# ⚡ entv - The eNative CLI

The official package manager and scaffolding tool for the **EcoWestern eNative SDK**. 

`entv` is designed to get you from zero to a compiling, cross-platform desktop/mobile app in seconds. It handles all the boilerplate, wires up the eNative core engine, and provides a seamless workflow for building modern GUI applications in pure Rust.

## 🚀 Getting Started

### Prerequisites
Make sure you have [Rust and Cargo](https://rustup.rs/) installed. If you are building for MatePC (Linux/Wayland/SwayFX), ensure your local display server environment is configured.

### Installation
Since `entv` is built in Rust, you can install it globally using Cargo:

```bash
# Install from crates.io (Once published)
cargo install entv

# Or install locally from source
cargo install --path .
```

## 🛠️ Usage

### Create a New Project
Start a new eNative application with a single command.

```bash
entv new MyAwesomeApp
```

This will create a new directory `MyAwesomeApp` with the following structure:

```
MyAwesomeApp/
├── src/
│   └── main.rs
└── Cargo.toml
```

### Run Your App
Navigate into your project directory and run the eNative engine:

```bash
cd MyAwesomeApp
entv run
```

### Add Plugins
eNative uses a plugin architecture for platform-specific features. Add them via Cargo:

```bash
entv add camera
```

### Development
To run the CLI locally during development:

```bash
cargo run -- new MyProject
cargo run -- run
```

## 📄 License

This project is dual-licensed under the terms of both the [MIT](LICENSE-MIT) license and the [Apache License (Version 2.0)](LICENSE-APACHE).