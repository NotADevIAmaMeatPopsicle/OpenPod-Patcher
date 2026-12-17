# Contributing

Contributions to **OpenPod-Patcher** are welcome. Please keep the following guidelines in mind before opening a pull request:

1. **Developer Certificate of Origin (DCO):** Every commit must include a `Signed-off-by:` trailer certifying that you have the right to submit the contribution under the Apache-2.0 license (`git commit -s`). See [developercertificate.org](https://developercertificate.org/).
2. **Protect factory partitions:** Never flash, erase, or format `persist`, `modem`, `bt_firmware`, `modemst1`, `modemst2`, or `aboot` during standard OS installs or upgrades. Factory-partition restore must remain locked behind explicit Advanced Mode confirmation + SHA-256 verification.
3. **Zero bundled binaries, APKs, or private data:** Never commit APKs, ROM images, partition dumps, compiled executables, device serials, factory MAC addresses, or credentials. Upstream apps in `src/catalog.rs` must download directly from official upstream releases.
4. **Verify builds:** Run `cargo check` / `cargo test` before submitting Rust changes.
5. **Line endings:** Use LF (`\n`) for Rust, TOML, Markdown, YAML, and shell files.
