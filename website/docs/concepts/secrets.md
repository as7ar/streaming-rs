---
title: Handling keys
---

# Handling keys

Treat alertbox keys, page keys, API keys, tokens and cookies like passwords.

- Read them from environment variables instead of writing them in code.
- Keep `.env` files out of git.
- The library hides keys in `Debug` output and HTTP errors. Take care with your own logs.

```rust no_run
let key = std::env::var("TOONATION_KEY").expect("TOONATION_KEY is required");
```
