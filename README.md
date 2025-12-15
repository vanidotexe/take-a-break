# Take A Break
 
[![Rust](https://img.shields.io/badge/Rust-000?logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-MIT-000?logo=github&logoColor=white&labelColor=black)](LICENSE)

A tiny Rust CLI that schedules a system action (shutdown, reboot, hibernate, sleep) to run after a timer.

Open source: Feel free to use, modify, and improve this project.

## Quick Start

- Build:
`cargo build --release`
- Make the binary available on your PATH (e.g., add `target/release` to PATH)
- Run:
	```bash
	# Examples
	take-a-break -s 1h -o hibernate
	take-a-break -s now -o shutdown
	```

## Options

- `-s` : time until the action runs (e.g. `1m`, `10m`, `1h`)
- `-o` : action to perform (`shutdown`, `reboot`, `hibernate`, `sleep`)
- `-h` : print usage information
