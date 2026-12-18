# Day 10: Expense Tracker (Rust)

A terminal expense tracker. Expenses are saved to a JSON file, so they stay after you close the program.

## Usage

```bash
cargo run -- add "Lunch" 150
cargo run -- list
cargo run -- total
```

## Notes

- Data is stored in `expenses.json` in the current folder.
- Amounts are stored as whole numbers (for example, rupees with no decimals).
