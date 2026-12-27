# Contribute to VAY Engine

Start with [Copper Crossing](docs/Guide.md) or try a [good first issue](https://github.com/vaytechlounge/VAY-Engine/labels/good%20first%20issue). Questions and early designs belong in [Discussions](https://github.com/vaytechlounge/VAY-Engine/discussions). Be constructive, respect different experience levels and keep feedback focused on the work.

## Your first change

1. Follow the [build instructions](README.md#run-on-windows). Fork the repository and create a branch from main.
2. Reproduce the problem. For editor bugs, note the starting project, clicks, OS, GPU and engine version. Remove private paths and assets from examples.
3. Keep each pull request focused. Include a regression test for behavior changes. Keep existing projects readable or document migrations.
4. Run the checks below and describe what you tested. For visual changes include a screenshot and verify the editor at a smaller window size.
5. Open a pull request against main. Link the issue and explain any remaining limitations.

```sh
cargo fmt --check
cargo test --locked
cargo build --locked
cargo run --locked -- --self-test
```

Submit only work you can share under the [MIT license](LICENSE). Identify third-party material and include its license. Keep personal game projects, builds and credentials out of commits. See [branding](BRANDING.md) and [security](SECURITY.md).
