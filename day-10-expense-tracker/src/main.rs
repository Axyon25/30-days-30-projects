use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::Path;

const DB_FILE: &str = "expenses.json";

#[derive(Serialize, Deserialize, Debug, Clone)]
struct Expense {
    id: u32,
    description: String,
    amount: u64,
}

/// Track your expenses in a JSON file
#[derive(Parser)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Add a new expense
    Add {
        /// What you spent on
        description: String,
        /// Amount in whole units
        amount: u64,
    },
    /// List all expenses
    List,
    /// Show the total of all expenses
    Total,
}

fn load(path: &Path) -> Result<Vec<Expense>, String> {
    if !path.exists() {
        return Ok(Vec::new());
    }
    let text = fs::read_to_string(path)
        .map_err(|e| format!("could not read {}: {e}", path.display()))?;
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    serde_json::from_str(&text)
        .map_err(|e| format!("could not parse {}: {e}", path.display()))
}

fn save(path: &Path, expenses: &[Expense]) -> Result<(), String> {
    let text = serde_json::to_string_pretty(expenses).map_err(|e| e.to_string())?;
    fs::write(path, text).map_err(|e| format!("could not write {}: {e}", path.display()))
}

fn add_expense(expenses: &mut Vec<Expense>, description: String, amount: u64) -> Expense {
    let id = expenses.iter().map(|e| e.id).max().unwrap_or(0) + 1;
    let expense = Expense { id, description, amount };
    expenses.push(expense.clone());
    expense
}

fn total(expenses: &[Expense]) -> u64 {
    expenses.iter().map(|e| e.amount).sum()
}

fn run(cli: Cli, path: &Path) -> Result<(), String> {
    let mut expenses = load(path)?;

    match cli.command {
        Command::Add { description, amount } => {
            let expense = add_expense(&mut expenses, description, amount);
            save(path, &expenses)?;
            println!("Added #{}: {} ({})", expense.id, expense.description, expense.amount);
        }
        Command::List => {
            if expenses.is_empty() {
                println!("No expenses yet.");
            }
            for e in &expenses {
                println!("#{:<4} {:<30} {:>8}", e.id, e.description, e.amount);
            }
        }
        Command::Total => {
            println!("Total: {}", total(&expenses));
        }
    }
    Ok(())
}

fn main() {
    let cli = Cli::parse();
    if let Err(message) = run(cli, Path::new(DB_FILE)) {
        eprintln!("Error: {message}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids_increase() {
        let mut list = Vec::new();
        let first = add_expense(&mut list, "Tea".into(), 20);
        let second = add_expense(&mut list, "Snacks".into(), 50);
        assert_eq!(first.id, 1);
        assert_eq!(second.id, 2);
    }

    #[test]
    fn total_sums_amounts() {
        let mut list = Vec::new();
        add_expense(&mut list, "Tea".into(), 20);
        add_expense(&mut list, "Snacks".into(), 50);
        assert_eq!(total(&list), 70);
    }

    #[test]
    fn empty_total_is_zero() {
        assert_eq!(total(&[]), 0);
    }
}