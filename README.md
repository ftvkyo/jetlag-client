# jetlag-client

Web client for Jetlag.
Written in Rust, compiled to WebAssembly, and rendered to HTML with [clay](https://github.com/sidney-pauly/clay).


## Prerequisites

`nix-shell` provides all tools.
Without Nix, install:

- Rust with the `wasm32-unknown-unknown` target
- `wasm-pack`
- `clang` and `llvm-ar` that can target wasm32 (clay compiles its C core)
- Node.js and npm

When bumping `wasm-bindgen` in `Cargo.lock`, bump `wasm-bindgen-cli` in `shell.nix` to the same version.


## Building

```sh
npm ci
npm run build
```

This builds the wasm package into `pkg/`, typechecks `main.ts` and bundles everything into `dist/`.


## Development

```sh
npm run wasm
npm run dev
```

Rerun `npm run wasm` after changing Rust code.

The client talks to [jetlag-server](https://github.com/sidney-pauly/jetlag) at `http://localhost:5097` (see `src/app.rs`).


## Working on clay

clay is pinned in both `Cargo.lock` and `package-lock.json`; keep both at the same commit.

To build against a local checkout in `../clay` instead, run `npm install --no-save ../clay` and put this into `.cargo/config.toml`:

```toml
[patch."https://github.com/ftvkyo/clay"]
clay-layout = { path = "../clay" }
```

Neither is meant to be committed, including the change this makes to `Cargo.lock`.
