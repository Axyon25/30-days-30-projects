# Day 12: JWT Decoder (Rust)

Decodes a JSON Web Token and prints its header and payload. It also shows whether the `exp` claim has passed.

## Usage

```bash
cargo run -- <token>
```

## Notes

- This tool does NOT verify the signature. Anyone can create a token that decodes fine.
- Never trust a token's contents until its signature is verified by the server that issued it.
- A JWT has three parts separated by dots: header, payload, signature.
