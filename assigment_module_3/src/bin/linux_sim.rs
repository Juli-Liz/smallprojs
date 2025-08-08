use std::process::Command;
use std::fs::{File, OpenOptions};
use std::io::{self, Write, BufRead, BufReader};

struct LinuxAgent {
    path: String,
    count: usize,
}

impl LinuxAgent {
    fn new(path: &str) -> LinuxAgent {
        // Ensure the file exists
        File::create(path).ok();
        LinuxAgent { path: path.to_string(), count: 0 }
    }

    fn accept_linux_command_from_user() -> String {
        print!("$ ");
        io::stdout().flush().unwrap();

        let mut buf = String::new();
        io::stdin().read_line(&mut buf).unwrap();
        buf.trim().to_string()
    }

    fn executing_os_commands_linux(&mut self, command_full: &str) {
        if command_full.is_empty() {
            return;
        }

        // split command and args by whitespace
        let parts: Vec<&str> = command_full.split_whitespace().collect();
        if parts.is_empty() {
            return;
        }
        let cmd = parts[0];
        let args = &parts[1..];

        self.count += 1;

        let result = Command::new(cmd).args(args).output();
        match result {
            Ok(out) => {
                let stdout = String::from_utf8_lossy(&out.stdout);
                let stderr = String::from_utf8_lossy(&out.stderr);

                let mut record = String::new();
                record.push_str(&format!("\n#{} $ {}\n", self.count, command_full));
                if !stdout.is_empty() {
                    record.push_str(&stdout);
                }
                if !stderr.is_empty() {
                    record.push_str(&stderr);
                }

                self.save_results(record);

                if out.status.success() {
                    println!("[ok]");
                } else {
                    println!("[error]");
                }
            }
            Err(e) => {
                let record = format!("\n#{} $ {}\nERROR: {}\n", self.count, command_full, e);
                self.save_results(record);
                println!("ERROR: {}", e);
            }
        }
    }

    fn save_results(&self, content: String) {
        let mut f = OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .expect("open history file");
        f.write_all(content.as_bytes()).expect("write history");
    }

    fn show_results(&self) {
        println!("\n===== Command History ({}) =====", self.path);
        let file = File::open(&self.path).unwrap_or_else(|_| File::create(&self.path).unwrap());
        let reader = BufReader::new(file);
        for line in reader.lines() {
            if let Ok(l) = line {
                println!("{}", l);
            }
        }
    }
}

fn main() {
    let mut agent = LinuxAgent::new("command_history.txt");
    println!("Linux Command Simulator. Type 'exit' or 'quit' to stop.");

    loop {
        let cmd = LinuxAgent::accept_linux_command_from_user();
        if cmd == "exit" || cmd == "quit" {
            break;
        }
        if cmd.is_empty() {
            continue;
        }
        agent.executing_os_commands_linux(&cmd);
    }

    agent.show_results();
}
