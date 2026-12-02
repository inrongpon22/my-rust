use std::env;
use std::fs;

const FILE: &str = "todos.txt";

struct Task {
    done: bool,
    text: String,
}

fn load() -> Vec<Task> {
    let content = fs::read_to_string(FILE).unwrap_or_default();
    content
        .lines()
        .filter_map(|line| {
            if let Some(text) = line.strip_prefix("[x] ") {
                Some(Task { done: true, text: text.to_string() })
            } else {
                line.strip_prefix("[ ] ")
                    .map(|text| Task { done: false, text: text.to_string() })
            }
        })
        .collect()
}

fn save(tasks: &[Task]) {
    let content: String = tasks
        .iter()
        .map(|t| format!("[{}] {}\n", if t.done { "x" } else { " " }, t.text))
        .collect();
    fs::write(FILE, content).expect("could not write todos.txt");
}

fn list(tasks: &[Task]) {
    if tasks.is_empty() {
        println!("No tasks yet. Add one with: todo add <text>");
    }
    for (i, t) in tasks.iter().enumerate() {
        println!("{}. [{}] {}", i + 1, if t.done { "x" } else { " " }, t.text);
    }
}

/// Turns a 1-based task number from the user into a valid 0-based index.
fn parse_index(arg: Option<&String>, len: usize) -> Option<usize> {
    let n: usize = arg?.parse().ok()?;
    (1..=len).contains(&n).then(|| n - 1)
}

fn usage() {
    println!("Usage:");
    println!("  todo add <text>    add a task");
    println!("  todo list          show all tasks");
    println!("  todo done <n>      mark task n as done");
    println!("  todo remove <n>    delete task n");
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut tasks = load();

    match args.first().map(String::as_str) {
        None | Some("list") => list(&tasks),
        Some("add") if args.len() > 1 => {
            let text = args[1..].join(" ");
            println!("Added: {text}");
            tasks.push(Task { done: false, text });
            save(&tasks);
        }
        Some(cmd @ ("done" | "remove")) => match parse_index(args.get(1), tasks.len()) {
            Some(i) if cmd == "done" => {
                tasks[i].done = true;
                println!("Done: {}", tasks[i].text);
                save(&tasks);
            }
            Some(i) => {
                let removed = tasks.remove(i);
                println!("Removed: {}", removed.text);
                save(&tasks);
            }
            None => println!("Please give a task number between 1 and {}.", tasks.len()),
        },
        _ => usage(),
    }
}
