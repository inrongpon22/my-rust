# todo

A very simple to-do list for the command line, written in Rust using only the standard library.

## Usage

```
cargo run -- add buy milk   # add a task
cargo run -- list           # show all tasks (also the default with no command)
cargo run -- done 1         # mark task 1 as done
cargo run -- remove 1       # delete task 1
```

Example output:

```
1. [x] buy milk
2. [ ] learn rust
```

## How it works

Tasks are saved in `todos.txt` in the folder you run the app from, one task per line:

```
[x] buy milk
[ ] learn rust
```

All the code is in `src/main.rs`.
