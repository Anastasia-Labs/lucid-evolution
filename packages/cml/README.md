# @lucid-evolution/cml

The [cardano-multiplatform-lib](https://github.com/dcSpark/cardano-multiplatform-lib) (CML) WebAssembly build that Lucid Evolution uses. It is vendored here so CML changes can ship together with the code that relies on them.

```ts
import * as CML from "@lucid-evolution/cml";
```

Node resolves the `nodejs` build in `dist/node`; bundlers, browsers and edge runtimes resolve the `bundler` build in `dist/browser`. Both builds share one `.d.ts`.

## Source

`rust/` holds the CML crates behind the `cardano-multiplatform-lib` wasm package (`core`, `crypto`, `chain`, `cip25`, `cip36` and `cml/wasm`), taken from [Anastasia-Labs/cardano-multiplatform-lib](https://github.com/Anastasia-Labs/cardano-multiplatform-lib) at `7950a78`, the source of `@anastasia-labs/cardano-multiplatform-lib-*@6.2.0-1`. The JSON schema generators are left out because the published typings never included their output.

## Changes from upstream

Each change is described in full in the git history of `packages/cml`.

- `Transaction.to_canonical_keeping_plutus_data` returns the transaction in canonical CBOR, with its ledger sets tagged 258, except for Plutus data: datums keep their encoding, and a redeemer keeps its own unless canonical encoding leaves its value unchanged (`chain/rust/src/transaction/canonical.rs`).
- `TransactionBuilder.utxo_output_cbor` returns the output of a UTxO the builder spends, references or holds as collateral.
- `TransactionBuilder.has_redeemers` tells whether the built witness set will hold redeemers, without building a draft.
- Fee estimates no longer deep-copy the transaction builder, and packed change and output fees are sized by adding up serialised sizes instead of rebuilding the transaction (`fees.rs`, `min_ada.rs`, `builders/tx_builder.rs`). Outputs with a communication datum still take the copying path.
- `OrderedHashMap` hashes its keys with foldhash instead of SipHash. Insertion order and encodings are unchanged; in Rust the map's hasher type, and so its `Deref` target and the type `take()` returns, differ from upstream.
- Plutus data CBOR reading/writing, cloning, release, comparison, hashing and node-format conversion use explicit work stacks (`chain/rust/src/plutus/{codec,traversal}.rs`). Encoding choices and stored map entries are preserved.
- Native scripts are read, written, copied, released and checked on explicit work stacks, and the count of an `n of k` script is a signed 64-bit integer, as in the ledger's CDDL (`chain/rust/src/transaction/native_script.rs`).
- The Node build is compiled with `opt-level = 3` and a 16 MiB shadow stack (see [Building](#building)).

## Building

`src/` holds the committed wasm-pack output; CI does not rebuild it. After changing the Rust code, regenerate it:

```bash
pnpm build-local
pnpm build
```

`rust-toolchain.toml` pins the Rust toolchain and its `wasm32-unknown-unknown` target. The committed output was built with wasm-pack 0.15.0 and binaryen's `wasm-opt` 130 on `PATH`, which wasm-pack uses instead of downloading its own. Other versions of either may produce different wasm.

`build-local` runs wasm-pack with `WASM_BINDGEN_WEAKREF=1`, so CML objects are freed by a `FinalizationRegistry` as well as by `.free()`, matching the published `@anastasia-labs` packages.

The browser build keeps the workspace's `opt-level = "z"`, as upstream does, so bundles stay small (2.9 MB, 0.9 MB gzipped). The Node build is compiled with `opt-level = 3` instead: it is 4.7 MB, and it decodes and encodes Plutus data 2–4× faster.

The Node build retains its 16 MiB wasm shadow stack. Plutus data and native script nesting is handled by explicit work stacks in both builds, except in their JSON forms: the public API tests cover 10,000 nested constructors, lists and maps, byte strings inside lists, copied values, canonical map-key ordering and incomplete inputs, using Node's default call-stack size.

Run the public API checks against the generated outputs after rebuilding:

```bash
pnpm build
pnpm test
```

The browser checks load the unchanged bundler output through Node's experimental WebAssembly module loader. Native public API checks, including a 256 KiB thread stack, run with `cargo test -p cml-chain --test plutus_depth --test native_script_depth` from `rust/`.

## License

MIT. See `LICENSE`, `LICENSE-EMURGO` and `LICENSE-IOHK`.
