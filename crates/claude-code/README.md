# Claude Code

A crate for running the claude code binary in Rust.

## Example

```rust
let options = Options {
    model: Some("haiku".into()),
    max_budget_usd: Some(0.5),
    ..Options::default()
};

let future = ClaudeCode::new().run(&options, "What is 2 + 2?");
let run = tokio::time::timeout(Duration::from_secs(60), future).await??;

if !run.result.is_error {
    println!("{:?}", run.result.text);
}
```

The crate runs the `claude` in `PATH`. Its types agree with the version in `CLAUDE_CODE_VERSION`.
