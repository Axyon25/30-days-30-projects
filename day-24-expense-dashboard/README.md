# Day 24: Expense Dashboard (Rust, axum, SQLite)

A browser dashboard to track expenses. Add and delete expenses, and see the count and total at the top.

## Usage

```bash
cargo run
```

Then open http://127.0.0.1:3000 in your browser.

## API

| Method | Path | Description |
|---|---|---|
| GET | `/` | The dashboard page |
| GET | `/expenses` | List all expenses |
| POST | `/expenses` | Body: `{"description": "...", "amount": 150}` |
| DELETE | `/expenses/{id}` | Delete an expense |
| GET | `/summary` | Count and total of all expenses |

## Notes

- Amounts are whole numbers (for example, rupees with no decimals).
- Data is stored in `expenses.db`, which is git-ignored.
