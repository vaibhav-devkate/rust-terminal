<div align="center">
  <img src="icon.png" width="100"/>
  <h1>Rust Terminal GUI</h1>
  <p>A cross-platform, native desktop terminal emulator & custom shell written entirely in Rust.</p>
</div>

![Rust](https://img.shields.io/badge/rust-%23000000.svg?style=for-the-badge&logo=rust&logoColor=white)
![Ubuntu](https://img.shields.io/badge/Ubuntu-E95420?style=for-the-badge&logo=ubuntu&logoColor=white)
![Windows](https://img.shields.io/badge/Windows-0078D6?style=for-the-badge&logo=windows&logoColor=white)
![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=for-the-badge)

A blazingly-fast standalone custom shell packaged securely inside a native cross-platform GUI window. It utilizes [`egui`](https://github.com/emilk/egui) for a gorgeous, responsive interface and accurately maps pipeline processes across multiple OS environments without Unix-specific bindings.

## ✨ Features

- **Genuine Cross-Platform Compatibility**: Executes reliably on Windows, macOS, Linux, and handles Mobile (iOS/Android) sandbox restrictions gracefully without using strict POSIX bindings.
- **Classic Aubergine Aesthetics**: Configured visually out of the box to emulate the exact layout, `$USER@$HOST` prompt tracking, and legendary Aubergine Purple color scheme of the beloved default Ubuntu GNOME terminal!
- **Piped Asynchronous Execution**: Handles nested processes smoothly utilizing `std::process::Stdio::piped()`. Your longest scripts will never block or lock up the main generic `egui` UI interface thread!
- **Rich I/O Redirection Support**: Completely parses nested commands tracking background execution constraints (`&`) and natively captures data redirection (`|`, `>`, `>>`, `<`) safely mapped out as an underlying Abstract Syntax Tree (AST).
- **Core Internal Built-ins**: Ships standard integrated support for path mappings: `cd`, `echo`, `pwd`, and `exit`!

## 🚀 Quick Start

Ensure you have [Rust & Cargo](https://rustup.rs/) installed properly.

```bash
# Clone the repository
git clone https://github.com/your-username/rust-terminal.git

# Move into the workspace
cd rust-terminal

# Compile and launch the terminal 
cargo run --release
```

## 🛠️ Architecture 

The application is modularized distinctly directly in `/src` logic pools:
- `parser/`: Performs robust tokenization across pipelines via string buffering and mapping token arrays seamlessly to our AST struct representations.
- `executor/`: Iterates aggressively through tracked pipeline ASTs. Uses generic threaded mappings and `std::sync::mpsc` channels to route child standard output streams robustly over memory.
- `builtins/`: Evaluates simple path operations bypassing exterior binary calls completely for maximum performance mapping standard commands securely inside the generic terminal closure. 

## 🤝 Contribution Guidelines

We absolutely welcome pull requests! Feel free to branch out and implement your own color schemas or execution logic variants! 

1. Fork the Project
2. Create your Feature Branch (`git checkout -b feature/AmazingAddition`)
3. Commit your Changes (`git commit -m 'Add some AmazingAddition'`)
4. Push to the Branch (`git push origin feature/AmazingAddition`)
5. Open a Pull Request

## 📄 License

Distributed under the MIT License. See `LICENSE` for more information.
