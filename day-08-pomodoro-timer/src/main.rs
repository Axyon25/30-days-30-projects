use clap::Parser;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

/// Pomodoro timer for the terminal
#[derive(Parser)]
struct Cli {
    /// Work session length in minutes
    #[arg(long, default_value_t = 25)]
    work: u64,

    /// Short break length in minutes
    #[arg(long, default_value_t = 5)]
    short_break: u64,

    /// Number of work sessions
    #[arg(long, default_value_t = 4)]
    cycles: u32,
}

fn format_time(total_seconds: u64) -> String {
    format!("{:02}:{:02}", total_seconds / 60, total_seconds % 60)
}

fn countdown(label: &str, minutes: u64) {
    let total = minutes * 60;
    for remaining in (1..=total).rev() {
        print!("\r{label}: {} ", format_time(remaining));
        let _ = io::stdout().flush();
        thread::sleep(Duration::from_secs(1));
    }
    // \x07 is the terminal bell
    println!("\r{label}: done!          \x07");
}

fn main() {
    let cli = Cli::parse();

    if cli.work == 0 || cli.cycles == 0 {
        eprintln!("Error: work minutes and cycles must be at least 1");
        std::process::exit(1);
    }

    for cycle in 1..=cli.cycles {
        println!("\nSession {cycle} of {}: focus time", cli.cycles);
        countdown("Work", cli.work);

        // No break after the last session
        if cycle < cli.cycles {
            println!("Short break");
            countdown("Break", cli.short_break);
        }
    }

    println!("\nAll sessions complete. Nice work!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_minutes_and_seconds() {
        assert_eq!(format_time(0), "00:00");
        assert_eq!(format_time(65), "01:05");
        assert_eq!(format_time(25 * 60), "25:00");
    }
}