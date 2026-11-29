# chance

A randomness studio with a Rust command-line tool, MCP server, HTTP API, and static web console.

**Who it is for:** people who want auditable randomness from selectable sources rather than a browser `Math.random` demo.

## Quick start

```bash
git clone https://github.com/simongonzalezdc/chance.git
cd chance
cargo build
cargo run -- roll d20
```

## CLI

The `chance` command provides these verbs: `roll`, `flip`, `draw`, `pick`, `shuffle`, `int`, `bytes`, `uuid`, `password`, `runes`, `iching`, `tarot`, `dominoes`, `roulette`, `lottery`, `knucklebones`, `teetotum`, `cowrie`, `lots`, `serve`, `mcp`, `tui`, and `sources`. Use `chance --help` or `chance <verb> --help` for options.

## MCP and HTTP API

- `chance mcp` runs the Model Context Protocol server over standard input/output.
- `chance serve` starts the HTTP API used by the web console; use `chance serve --help` for options.
- The API is also available as library-backed HTTP routes when the server is running.

## Web console

`web/index.html` is a static console. GitHub Pages can host these files, but GitHub Pages has no generation API: generation requires a separately running `chance serve` API, configured for the page's origin and CORS. A seeded or non-cryptographic source can be deterministic or unsuitable for security-sensitive use. For security-sensitive random bytes or passwords, select `os-csprng` or unseeded `chacha20` and keep the seed empty.
