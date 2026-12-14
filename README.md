# io-uring-x1

Experiments with Linux io_uring from its primitives, in Rust, toward io_uring as the kernel
interface of a message-based actor system built on
[zc-ring-x1](https://github.com/winksaville/zc-ring-x1)'s pool and queues.

- `src/ring.rs`: an io_uring set up, mapped, and driven by hand with rustix, at chosen queue depths.
- `src/driver.rs`: NOPs carried to the ring and back over two zc-ring-x1 spsc queues.
- `io-uring-x1 [--sq-entries N] [--cq-entries N]` runs a caller and the driver on two threads and
  prints the round trip.

How it works, and the memory rules zero-copy rests on, is [notes/io-uring.md](notes/io-uring.md).
zc-ring-x1 is a git dependency, pinned by tag in `Cargo.toml`, so a clone builds on its own.

## Building and changing it

`cargo xtask run` builds and runs it, and `cargo install --path . --locked` installs it. Every task,
validating and installing a development build among them, and how a change is made are in
[CONTRIBUTING.md](CONTRIBUTING.md).

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or http://apache.org/licenses/LICENSE-2.0)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or http://opensource.org/licenses/MIT)
