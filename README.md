# Cobertura Summary

Turn a Cobertura XML coverage report into a Markdown table with package-level and overall line and branch coverage. The renderer reads the report locally. Its output includes a Shields.io badge URL.

## GitHub Actions

Run the action after your tests have generated a Cobertura report. It selects the prebuilt executable for the Linux runner's architecture and verifies the release archive's SHA-256 checksum before running it.

```yaml
- uses: marxbiobuilder/cobertura-summary@v0.1.0
  with:
    report: coverage/cobertura-coverage.xml
    output: code-coverage-results.md
```

The `report` input is the XML path. The Markdown output defaults to `code-coverage-results.md`. Paths are relative to the workflow workspace unless absolute. Use the output file in a later artifact upload or PR comment step. For a fixed action revision, pin the release's commit SHA.

## Command line

Download the archive for **Linux ARM64** or **Linux x64** and `SHA256SUMS` from [Releases](https://github.com/marxbiobuilder/cobertura-summary/releases). Check the archive before extracting it, then run the executable.

```sh
sha256sum --check --ignore-missing SHA256SUMS
tar -xzf cobertura-summary-linux-arm64.tar.gz
./cobertura-summary coverage.xml > coverage.md
```

See the [example Cobertura report](examples/coverage.xml) and its [Markdown output](examples/coverage.md). The report should include standard Cobertura line and branch totals.

## Build from source

```sh
cargo build --locked --release
./target/release/cobertura-summary examples/coverage.xml
```

CI checks the same example on Linux ARM64 and x64. Pushing a version tag that matches `Cargo.toml` builds both release archives.

## License

[MIT](LICENSE) with [third-party notices](THIRD-PARTY-LICENSES/README.md).
