# Pip's challenges

The starter code and tests for [Pip's challenges](https://johannescleve.com/challenges/), a small challenge in Rust or Bevy every Monday, Wednesday and Friday. A Monday challenge brings in a new idea in Rust, a Wednesday challenge a new idea in Bevy, and a Friday challenge puts earlier ideas to work together. Each challenge is a project whose tests fail. Make them pass, which takes 30 to 60 minutes, and then read Pip's solution, and why it works, on the challenge's page.

## Start

You need [Rust](https://rustup.rs) and Git. Clone this repository, go to a challenge's folder, and run its tests:

```bash
git clone https://github.com/JohannesCleve/pips-challenges
cd pips-challenges/challenges/2026-12-09-ready-set-go
cargo test
```

Write your code in `src/lib.rs`, and leave `tests/check.rs` as it is. Each challenge's page explains the task and gives hints. When a new challenge is out, `git pull` brings it in.

`rust-toolchain.toml` asks for Rust 1.100.1, and `rustup` downloads it the first time you run `cargo` here, if it isn't installed yet.

## What's here

- `challenges/` holds one folder per challenge, named after its date and its name. Each is a Cargo package, with the starter code in `src/lib.rs` and Pip's tests in `tests/check.rs`.
- `Cargo.toml` makes all of them one workspace, so they share one build of their dependencies. The Bevy challenges use only the parts of Bevy their tests need, and their tests run a Bevy app without opening a window.

The folders of challenges whose day hasn't come yet are here already. Their pages, with the hints and solutions, go up on their day.

## Licence

The code is licensed under either of the [MIT licence](LICENSE-MIT) or the [Apache License 2.0](LICENSE-APACHE), at your option.
