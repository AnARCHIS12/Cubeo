# Rules for coding agents in Cubeo

Cubeo is a fork of BoxCraft for Linux and FreeBSD. Follow [CONTRIBUTING.md](CONTRIBUTING.md), and these rules.

- Read [the specification](docs/SPEC.md), [the feature matrix](docs/FEATURES.md) and [the architecture](docs/ARCHITECTURE.md) before changing a workflow.
- Put operations in the engine so the desktop and the command line agree. Keep interface dependencies out of the model, host, I/O, engine and command line crates.
- Never present unsupported or untried behaviour as working. Say what was checked.
- Never weaken or skip a test to make a check pass. A bug fix adds a test that fails without it.
- Preserve existing machine data on failure. Keep hardware tests opt-in. Inspecting a file never launches, mounts, extracts or installs anything.
- Keep secrets, personal details and local paths out of code, logs, fixtures and pictures.
- Work from public behaviour and published formats only. Record the provenance and licence of every asset and bundled program.
- Run `cargo xtask layers`, `cargo xtask parity` and `cargo xtask widgets` besides the checks in CONTRIBUTING. Build the desktop from craft-ui components and theme tokens.
- After a visible change, update the README pictures ([guide](docs/SCREENSHOTS.md)).
- Ask before publishing a release or doing anything a new commit cannot undo.
