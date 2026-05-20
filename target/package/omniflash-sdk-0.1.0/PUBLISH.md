# Publish `omniflash-sdk` to crates.io

1. Install Rust: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`.
2. Log in at <https://crates.io/> with GitHub OAuth. **Verify your email at <https://crates.io/settings/profile>** — crates.io won't accept uploads otherwise.
3. Create an API token at <https://crates.io/settings/tokens> with `publish-new` + `publish-update` scopes.
4. Publish:

```bash
cd rust
CARGO_REGISTRY_TOKEN=cio_xxxxxxxxxxxx cargo publish
```
