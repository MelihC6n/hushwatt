# Contributing

Thanks for helping. English and Turkish are both fine.

- **Bugs, device results and ideas:** use the [issue forms](https://github.com/MelihC6n/hushwatt/issues/new/choose).
- **Questions:** ask in [Discussions](https://github.com/MelihC6n/hushwatt/discussions).
- **Security problems:** see [SECURITY.md](SECURITY.md). Please don't open an issue for them.

## Translations

German, Spanish, Brazilian Portuguese and French need a native speaker's review. App text is in `src/i18n.rs`, website text in `site/content.mjs`. Corrections of a single sentence are welcome too, also as an issue.

## Code

You need Rust and the Windows SDK. For anything bigger than a small fix, open an issue first, so no work is wasted.

```
cargo test
cargo build --release
node site/build.mjs && node site/check.mjs
```

Build with `HUSHWATT_APP=HushWattTest` set to get a separate copy that leaves an installed HushWatt alone. It still changes the real Windows power mode.

What a change has to keep:

- The mode shown is the one read back from Windows, not the last click.
- The original speed limit is saved before it is changed and always comes back.
- No administrator rights, driver, polling or network access.
- Rules live in `src/engine.rs` and `src/status.rs`, without Windows calls, and have tests.
- Don't copy code from GPL projects; HushWatt is under the MIT License.
