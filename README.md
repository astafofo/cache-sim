# cache-sim

Compare FIFO, LRU and LFU cache policies against synthetic access sequences.

## Features

- Configurable capacity
- deterministic synthetic traces
- per-policy hits/misses
- hit-rate report.

## Requirements

Rust 1.75+ and Cargo.

## Installation

```sh
cargo build --release
```

## Usage

```sh
cargo run -- --help
cargo run -- --capacity 4 --length 100
```

## License

MIT. See [LICENSE](LICENSE).

## Author

Astafofo: [GitHub](https://github.com/astafofo)
