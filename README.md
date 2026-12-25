# Pintu

Turn a photo into a colouring page or a jigsaw puzzle: <https://puzzle-coloring.pages.dev>

Drop a photo anywhere on the page, choose how much detail you want, and download it or print it.
Colouring pages have closed outlines on white paper. Puzzles have interlocking pieces, from 6 to
about 500, that you can cut again until you like them.

It works on a computer or a phone, in English and Traditional Chinese, and the photo never leaves
the device.

## Development

Needs [mise](https://mise.jdx.dev), Rust with rustup, Node 22 and pnpm.

```bash
make setup
make run
```

`make` lists the other targets. Run `make check` before a push; a push to `main` runs the tests
and deploys the site.

- `crates/pintu-core`: the image work, in Rust compiled to WebAssembly
- `web`: the interface, in plain JavaScript; the core runs in a worker
- `docs/spec.md`: what it does and how
