# Stalwart Webmail

Client-side rendered webmail client for Stalwart Mail Server built with Leptos.

## Project Goals

Fully vibe-coding for fun. Output must be usable software.

**How this project was implemented (so far)**
- Project generated using leptos-trunk
- All features was implemented using Claude Pro (Sonnet 4.5)
- CSS styles was not great with Claude, Codex helped fixed it.


## Features

- OAuth authentication with auto client registration
- Thread-style email viewing
- Gmail-inspired UI/UX

## Development

Requirements:
- Rust nightly
- `wasm32-unknown-unknown` target
- Trunk

```sh
# Install tools
cargo install trunk
rustup target add wasm32-unknown-unknown

# Run development server
trunk serve --port 3000 --open
```

## Build

```sh
trunk build --release
```

Output in `dist/` folder - deploy to any static site host.

## Documentation

See [CLAUDE.md](CLAUDE.md) for development guidelines.
