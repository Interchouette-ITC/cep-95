# CEP-95 tip (Odra)

Demo **CEP-95** NFT contract for [ceps-rust-ts-client](https://github.com/Interchouette-ITC/ceps-rust-ts-client), built with [Odra](https://github.com/odradev/odra) `odra-modules` 2.9.1.

Implements the [CEP-95](https://github.com/casper-network/ceps/blob/master/text/0095-nft-standard.md) interface plus owner-gated `mint` / owner-only `burn` (same shape as Odra `OwnedCep95`).

## Build

Requires: Rust (toolchain from `rust-toolchain`), `wasm32-unknown-unknown`, [`cargo-odra`](https://github.com/odradev/cargo-odra), `wasm-strip`, `wasm-opt` (>= 121).

```bash
rustup target add wasm32-unknown-unknown   # from this directory
make build-contract
# -> tests/wasm/cep95.wasm
```

## Remotes

| Remote | URL                                           |
| ------ | --------------------------------------------- |
| origin | `git@github.com:Interchouette-ITC/cep-95.git` |
| dev    | `git@github.com:gRoussac/cep-95.git`          |

Tip branch for client CI: `ceps-client-test`.
