# Rust To-Do CLI

A simple command-line to-do app built with Rust.

## Features

- Add tasks
- List tasks
- Mark tasks as done
- Delete tasks

## Run

```bash
cargo run -- add "Learn Rust"
cargo run -- list
cargo run -- done 1
cargo run -- delete 1
```

## Project Structure

```text
rust-todo-cli/
├── src/
│   └── main.rs
├── tasks.json
├── Cargo.toml
├── .gitignore
└── README.md
```
