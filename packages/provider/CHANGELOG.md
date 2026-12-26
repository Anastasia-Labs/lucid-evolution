# @lucid-evolution/provider

## 0.4.9

### Patch Changes

- Updated dependencies [[`cb5b4f6`](https://github.com/Anastasia-Labs/lucid-evolution/commit/cb5b4f6675646931f6b8ca5ef80c5c498459dc55)]:
  - @lucid-evolution/cml@0.1.3
  - @lucid-evolution/wallet@0.4.9
  - @lucid-evolution/core-types@0.5.3
  - @lucid-evolution/core-utils@0.2.3
  - @lucid-evolution/utils@0.3.1

## 0.4.8

### Patch Changes

- Updated dependencies [[`659c1e8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/659c1e8e7a39c1786194aa046d0e4bda3143c8f2)]:
  - @lucid-evolution/utils@0.3.0
  - @lucid-evolution/wallet@0.4.8

## 0.4.7

### Patch Changes

- Updated dependencies []:
  - @lucid-evolution/utils@0.2.7
  - @lucid-evolution/wallet@0.4.7

## 0.4.6

### Patch Changes

- Updated dependencies []:
  - @lucid-evolution/utils@0.2.6
  - @lucid-evolution/wallet@0.4.6

## 0.4.5

### Patch Changes

- Updated dependencies []:
  - @lucid-evolution/utils@0.2.5
  - @lucid-evolution/wallet@0.4.5

## 0.4.4

### Patch Changes

- Updated dependencies []:
  - @lucid-evolution/utils@0.2.4
  - @lucid-evolution/wallet@0.4.4

## 0.4.3

### Patch Changes

- Updated dependencies [[`b1c15de`](https://github.com/Anastasia-Labs/lucid-evolution/commit/b1c15dea1c18e45ba2c6a10d4f3117552d6671e5)]:
  - @lucid-evolution/cml@0.1.2
  - @lucid-evolution/core-types@0.5.2
  - @lucid-evolution/core-utils@0.2.2
  - @lucid-evolution/utils@0.2.3
  - @lucid-evolution/wallet@0.4.3

## 0.4.2

### Patch Changes

- Updated dependencies []:
  - @lucid-evolution/utils@0.2.2
  - @lucid-evolution/wallet@0.4.2

## 0.4.1

### Patch Changes

- [#755](https://github.com/Anastasia-Labs/lucid-evolution/pull/755) [`ebb5f33`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ebb5f3391335e0c91e2d46b4978738eb333293bc) Thanks [@colll78](https://github.com/colll78)! - Speed up importing Lucid, building transactions and running the emulator without changing the transactions built. Effect modules are imported by path, and DRep ids are parsed without loading `@cardano-sdk/core`, so importing Lucid takes about 430 ms instead of about 515 ms. Canonicalising a transaction is a single CML call (`Transaction.to_canonical_keeping_plutus_data`), about four times faster. Plutus schemas are built without cloning nested schemas. On Node, the emulator verifies vkey witnesses with the native Ed25519 (about three times faster), seed wallets derive their root key with the native PBKDF2, and hex is encoded and decoded with the native codec; other runtimes keep the existing code. In a benchmark of 24 transaction shapes, the geometric mean time to build a transaction fell by about a quarter (2.9 to 2.1 ms). Most of that is for wallets that hold many tokens, which take about 39% less time, and where simple payments and mints build about twice as fast; for an ada-only wallet the gain is about 12%. CML sizes packed change and output fees without rebuilding the transaction, hashes the keys of its maps (policy ids, asset names and the like) with foldhash instead of SipHash, and has a new `TransactionBuilder.has_redeemers`, so Lucid no longer builds a draft just to check for redeemers.

  `@lucid-evolution/utils` now depends on `@scure/base` for bech32, and `@cardano-sdk/core` is only a development dependency, used by its tests.

- Updated dependencies [[`bd0591b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bd0591b0d3ae5424464f5f3082c7ab7d5b45614b), [`ebb5f33`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ebb5f3391335e0c91e2d46b4978738eb333293bc)]:
  - @lucid-evolution/utils@0.2.1
  - @lucid-evolution/cml@0.1.1
  - @lucid-evolution/core-utils@0.2.1
  - @lucid-evolution/wallet@0.4.1
  - @lucid-evolution/core-types@0.5.1

## 0.4.0

### Minor Changes

- [#752](https://github.com/Anastasia-Labs/lucid-evolution/pull/752) [`544ae00`](https://github.com/Anastasia-Labs/lucid-evolution/commit/544ae00309186ec335500c308078254594f4bcc0) Thanks [@colll78](https://github.com/colll78)! - Vendor cardano-multiplatform-lib as `@lucid-evolution/cml` and depend on it instead of `@anastasia-labs/cardano-multiplatform-lib-nodejs` and `-browser`. The API is unchanged. The Node build's wasm shadow stack is raised to 16 MiB so deeply nested Plutus data decodes; the browser build keeps the 1 MiB stack. Import CML from `@lucid-evolution/lucid` (or `@lucid-evolution/cml`): objects created by a separately installed `@anastasia-labs` CML belong to another wasm instance and cannot be passed to Lucid.

### Patch Changes

- Updated dependencies [[`544ae00`](https://github.com/Anastasia-Labs/lucid-evolution/commit/544ae00309186ec335500c308078254594f4bcc0), [`544ae00`](https://github.com/Anastasia-Labs/lucid-evolution/commit/544ae00309186ec335500c308078254594f4bcc0)]:
  - @lucid-evolution/cml@0.1.0
  - @lucid-evolution/utils@0.2.0
  - @lucid-evolution/core-types@0.5.0
  - @lucid-evolution/core-utils@0.2.0
  - @lucid-evolution/wallet@0.4.0

## 0.3.0

### Minor Changes

- [#747](https://github.com/Anastasia-Labs/lucid-evolution/pull/747) [`1068b3a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/1068b3a1004af7d4a4670e7216b479ed526f37dd) Thanks [@colll78](https://github.com/colll78)! - Remove Maestro provider (Maestro has shut down its Cardano API).

  The `Maestro` class and its `MaestroConfig` / `MaestroSupportedNetworks` types are no longer exported from `@lucid-evolution/provider` or re-exported from `@lucid-evolution/lucid`. Use Blockfrost, Koios, Kupmios or a custom `Provider` instead.

### Patch Changes

- [#749](https://github.com/Anastasia-Labs/lucid-evolution/pull/749) [`a05edf1`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a05edf18182eb9ab3bcb383ccbdc71ab36488a61) Thanks [@colll78](https://github.com/colll78)! - The emulator now rejects under-collateralised transactions as the ledger does. A transaction with redeemers must have collateral inputs (at most `maxCollateralInputs`), its collateral inputs minus the collateral return must hold only ADA and cover `collateralPercentage` of the fee, `total_collateral`, when present, must equal that balance, and a collateral return must hold at least its minimum ADA (`NoCollateralInputs`, `TooManyCollateralInputs`, `CollateralContainsNonADA`, `InsufficientCollateral`, `IncorrectTotalCollateralField`, `BabbageOutputTooSmallUTxO`). Lucid's completion now fails with a clear error on insufficient collateral rather than producing such a transaction.

- [#749](https://github.com/Anastasia-Labs/lucid-evolution/pull/749) [`53a7061`](https://github.com/Anastasia-Labs/lucid-evolution/commit/53a706182cf6355ec8345a3f9be01bb128260b62) Thanks [@colll78](https://github.com/colll78)! - Make every emulator query and block agree with a scan of `emulator.ledger` again, however the ledger is edited. `ledger` and `transactionHistory` are plain own enumerable records once more, so `structuredClone`, spreading the emulator, `Object.defineProperty`, assigning `undefined` to an entry and sharing one record between emulators behave as they did before the indexed ledger. Editing a UTxO in place (its address, its assets, or swapping `utxo`) is seen by the next query, and a `pending` entry written into `transactionHistory` by hand is confirmed by the next block. Queries stay fast while only the emulator writes to the ledger; after a caller reads or replaces `emulator.ledger`, queries and blocks scan the record as they used to.

- [#749](https://github.com/Anastasia-Labs/lucid-evolution/pull/749) [`be630b1`](https://github.com/Anastasia-Labs/lucid-evolution/commit/be630b1be2eaafebf8802aaf12e2e8f9988a5c2c) Thanks [@colll78](https://github.com/colll78)! - Speed up the emulator. UTxO queries no longer enumerate the ledger record or parse every address, and keep returning results in ledger order. Blocks no longer enumerate the ledger or the transaction history. Reference script hashes are computed once per script. `submitTx` frees every CML object it creates, uses sets for its witness checks, and no longer reads a freed key list when it verifies a native script supplied through a script reference, which used to fail with "null pointer passed to rust". Direct edits to `emulator.ledger` (adding, replacing or deleting entries, setting `spent`, or assigning a new record) are still honoured.

- [#745](https://github.com/Anastasia-Labs/lucid-evolution/pull/745) [`53b85ee`](https://github.com/Anastasia-Labs/lucid-evolution/commit/53b85eef8b82397bc7918faff53cfc01fb3ae81b) Thanks [@colll78](https://github.com/colll78)! - Add `KupmiosOptions.fetchImpl`, the `fetch` a `Kupmios` instance uses for its Kupo and Ogmios requests. It receives the provider's abort signal. Without it, requests use the global `fetch` as before.

- [#749](https://github.com/Anastasia-Labs/lucid-evolution/pull/749) [`9e2a10a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9e2a10af3ba1570af3a7890b154cb12646cac705) Thanks [@colll78](https://github.com/colll78)! - Stop deserializing and hashing the same script over and over. `validatorToScriptHash` (and with it `mintingPolicyToId`, `validatorToAddress` and `validatorToRewardAddress`), `toScriptRef` and `applyDoubleCborEncoding` remember their results for up to 4096 distinct scripts (64 MiB at most), so `readFrom` with reference scripts, `attach.*` and the actions that delayed completion replays reuse one hash and one decoded copy of each script instead of decoding it from hex on every call. `applyDoubleCborEncoding` now reads the CBOR headers to tell raw, single and double encoded scripts apart rather than trial-decoding the whole script with cbor-x, and returns byte-identical results. A `complete()` that reads six 10 KB PlutusV3 reference scripts and spends one input locked by each is about 35% faster, and about 30% faster when a RedeemerBuilder makes completion replay the actions.

  The new `scriptCborBytes(script)` returns the CBOR bytes CML reads for a script, and `ScriptCache` is the bounded table behind these caches. The emulator uses it for its reference script hashes, which used to be an unbounded `Map` keyed by script text: V8 hashes strings longer than 16383 characters by their length only, so a lookup among many same-length scripts compared each of them in full.

- Updated dependencies [[`7583d72`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7583d72107446cbca8b977cca661758e42d035ec), [`9e2a10a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9e2a10af3ba1570af3a7890b154cb12646cac705), [`5ca7f92`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5ca7f925136d9c8054fe2986b612a8a269f77fa5), [`b95feb8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/b95feb819f9860e7bf8da61118e52db738f4c8e0), [`636661e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/636661ec7fd9c42d9f9f5be393f961cb1ebf080f)]:
  - @lucid-evolution/wallet@0.3.0
  - @lucid-evolution/utils@0.1.76
  - @lucid-evolution/core-types@0.4.0

## 0.2.6

### Patch Changes

- Updated dependencies []:
  - @lucid-evolution/utils@0.1.75
  - @lucid-evolution/wallet@0.2.3

## 0.2.5

### Patch Changes

- [#738](https://github.com/Anastasia-Labs/lucid-evolution/pull/738) [`5119df3`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5119df3120ad77c327363fdb1c43e4e2565d92c6) Thanks [@nau](https://github.com/nau)! - Report the protocol version from Koios, Kupmios and Maestro.

  `ProtocolParameters.protocolMajorVersion` was set only by Blockfrost and the emulator, so a build on
  any other provider left it `undefined`. Anything costing scripts then had to guess the protocol
  version, and a guess is wrong for any chain not on the version it assumes.

  No new requests: all three already fetch the field and dropped it on the floor. Koios decodes
  `protocol_major` / `protocol_minor`, Ogmios decodes `version: { major, minor }`, and Maestro returns
  `version` in the same response.

## 0.2.4

### Patch Changes

- [#732](https://github.com/Anastasia-Labs/lucid-evolution/pull/732) [`deaaac1`](https://github.com/Anastasia-Labs/lucid-evolution/commit/deaaac1dabf004910261def3bcc147c64ed2cb6f) Thanks [@colll78](https://github.com/colll78)! - Blockfrost requests now abort after a configurable `requestTimeoutMs` (default 30 seconds) instead of waiting for the runtime's socket timeout, five minutes under Node. Pass `new Blockfrost(url, projectId, { requestTimeoutMs })` to change it.

- [#732](https://github.com/Anastasia-Labs/lucid-evolution/pull/732) [`31e81d0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/31e81d09a87339fc7a5977f36eab7c8c95fc8ed1) Thanks [@colll78](https://github.com/colll78)! - Emulator: reject a transaction whose reference inputs overlap its inputs the way the ledger does. Protocol major versions 9 and 10 refuse any overlap (`BabbageNonDisjointRefInputs`); from major version 11 the overlap is refused only when the transaction runs a PlutusV3 script (`ReferenceInputsNotDisjointFromInputs`), since the check is part of building the PlutusV3 script context. The protocol version comes from `protocolParameters.protocolMajorVersion`, defaulting to 11 when unset.

## 0.2.3

### Patch Changes

- [#730](https://github.com/Anastasia-Labs/lucid-evolution/pull/730) [`225af02`](https://github.com/Anastasia-Labs/lucid-evolution/commit/225af02091fb92b3cab5b8885160c50c2c1b8ee0) Thanks [@colll78](https://github.com/colll78)! - Free the CML wasm objects that transaction building, signing, UTxO conversion, Plutus data serialization, seed-wallet derivation and the emulator create internally instead of leaving them to the wasm-bindgen finalizer. Long-running processes that build many transactions no longer grow the CML wasm memory by hundreds of megabytes before a major GC happens to run the finalizers. Adds `withCMLScope` and `freeCML` to `@lucid-evolution/core-utils`. The emulator's `evaluateTx` now reads the redeemer index with `key.index()` instead of `Number(key.index)`.

- Updated dependencies [[`225af02`](https://github.com/Anastasia-Labs/lucid-evolution/commit/225af02091fb92b3cab5b8885160c50c2c1b8ee0)]:
  - @lucid-evolution/core-utils@0.1.17
  - @lucid-evolution/utils@0.1.74
  - @lucid-evolution/wallet@0.2.2

## 0.2.2

### Patch Changes

- Updated dependencies []:
  - @lucid-evolution/utils@0.1.73
  - @lucid-evolution/wallet@0.2.1

## 0.2.1

### Patch Changes

- [#726](https://github.com/Anastasia-Labs/lucid-evolution/pull/726) [`a327257`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a3272573814059d86ffaa7b007dfdbd12a455f52) Thanks [@colll78](https://github.com/colll78)! - Resolve Kupo datum and script hashes in UTxO match queries and make Kupmios request and confirmation timeouts configurable. Kupmios now requires Kupo v2.10.0 or later.

## 0.2.0

### Minor Changes

- [#715](https://github.com/Anastasia-Labs/lucid-evolution/pull/715) [`0354017`](https://github.com/Anastasia-Labs/lucid-evolution/commit/03540179acf391dc1bae7fb098a16ace472bc19e) Thanks [@colll78](https://github.com/colll78)! - Add provider correctness and observation capabilities while preserving existing provider and wallet contracts.

  - Filter spent Emulator ledger entries from every public UTxO query and retain Emulator transaction status independently of output consumption.
  - Treat an empty wallet UTxO override as authoritative and add `clearUTxOOverride`.
  - Expose structured Kupmios and Ogmios errors with transport, HTTP, retry, operation, JSON-RPC, and cause metadata.
  - Add provider-neutral reward-account registration state, transaction status and cancellable confirmation waiting, and optional policy-ID UTxO lookup with a portable fallback.
  - Keep Kupmios unit queries exact for assets with an empty asset name instead of broadening them into policy queries.
  - Use validated per-Lucid-instance slot configuration throughout time conversion, transaction building, evaluation, signing, and script-context construction.

### Patch Changes

- Updated dependencies [[`0354017`](https://github.com/Anastasia-Labs/lucid-evolution/commit/03540179acf391dc1bae7fb098a16ace472bc19e)]:
  - @lucid-evolution/core-types@0.3.0
  - @lucid-evolution/wallet@0.2.0
  - @lucid-evolution/utils@0.1.72

## 0.1.97

### Patch Changes

- [#712](https://github.com/Anastasia-Labs/lucid-evolution/pull/712) [`0365cc5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0365cc5ef6e683863aa80306fc5ee5fa2407b00f) Thanks [@colll78](https://github.com/colll78)! - Maintain Ogmios v6 compatibility while accepting the `maxReferenceScriptsSizePerTransaction` protocol parameter returned by Ogmios >=7.0.0.

- Updated dependencies [[`0365cc5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0365cc5ef6e683863aa80306fc5ee5fa2407b00f)]:
  - @lucid-evolution/core-types@0.2.2
  - @lucid-evolution/utils@0.1.71
  - @lucid-evolution/wallet@0.1.77

## 0.1.96

### Patch Changes

- [#710](https://github.com/Anastasia-Labs/lucid-evolution/pull/710) [`cf9ffe0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/cf9ffe046a39fdd6fd331b2ffd1f83b48a0934e6) Thanks [@colll78](https://github.com/colll78)! - Update the bundled Aiken UPLC evaluator to uplc 1.1.22, expose protocol version metadata from Blockfrost protocol parameters, and pass protocol major version through the Scalus evaluator adapter when available.

- Updated dependencies [[`cf9ffe0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/cf9ffe046a39fdd6fd331b2ffd1f83b48a0934e6)]:
  - @lucid-evolution/core-types@0.2.1
  - @lucid-evolution/utils@0.1.70
  - @lucid-evolution/wallet@0.1.76

## 0.1.95

### Patch Changes

- [#695](https://github.com/Anastasia-Labs/lucid-evolution/pull/695) [`2b1557f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2b1557f3e1df1172da1f4472b92a73249071bd38) Thanks [@colll78](https://github.com/colll78)! - Add treasury donation transaction building through `donateToTreasury`, including provider-backed current treasury queries for Blockfrost, Koios, Kupmios/Ogmios, and the emulator.

- Updated dependencies [[`2b1557f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2b1557f3e1df1172da1f4472b92a73249071bd38), [`2b1557f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2b1557f3e1df1172da1f4472b92a73249071bd38)]:
  - @lucid-evolution/core-types@0.2.0
  - @lucid-evolution/utils@0.1.69
  - @lucid-evolution/wallet@0.1.75

## 0.1.94

### Patch Changes

- [#693](https://github.com/Anastasia-Labs/lucid-evolution/pull/693) [`92bcf1e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/92bcf1eb91bca2470584f288b60eb171446e17ab) Thanks [@colll78](https://github.com/colll78)! - Add optional certificate redeemer support to `registerStake` and `register.Stake`, using witnessed registration certificates when a redeemer is supplied while preserving the existing witnessless registration path otherwise.

  The emulator now recognizes witnessed stake registration certificates when validating certificate witnesses.

## 0.1.93

### Patch Changes

- Updated dependencies [[`775c4e9`](https://github.com/Anastasia-Labs/lucid-evolution/commit/775c4e94b1306f440b4170eee07cf63c48c0119f)]:
  - @lucid-evolution/core-types@0.1.24
  - @lucid-evolution/utils@0.1.68
  - @lucid-evolution/wallet@0.1.74

## 0.1.92

### Patch Changes

- [`3c2bce0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/3c2bce05f10f14eb436b5d7c1f0301774f89524e) Thanks [@colll78](https://github.com/colll78)! - Release the latest main branch fixes for provider cost models and the UPLC dependency update. This also bumps lucid so consumers receive the updated internal package versions.

- Updated dependencies [[`3c2bce0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/3c2bce05f10f14eb436b5d7c1f0301774f89524e)]:
  - @lucid-evolution/core-types@0.1.23
  - @lucid-evolution/utils@0.1.67
  - @lucid-evolution/wallet@0.1.73

## 0.1.91

### Patch Changes

- [`479014c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/479014c031a52ab5ba9bc0381b584634fac06e04) Thanks [@colll78](https://github.com/colll78)! - Fix Kupmios Kupo quantity decoding and harden Ogmios response handling.

## 0.1.90

### Patch Changes

- [#631](https://github.com/Anastasia-Labs/lucid-evolution/pull/631) [`35e9a99`](https://github.com/Anastasia-Labs/lucid-evolution/commit/35e9a99550cda2a47b482c325aaa397dcb0e9b0f) Thanks [@hadelive](https://github.com/hadelive)! - blockfrost provider returns only unspent utxo by outref

- Updated dependencies []:
  - @lucid-evolution/utils@0.1.66
  - @lucid-evolution/wallet@0.1.72

## 0.1.89

### Patch Changes

- [#576](https://github.com/Anastasia-Labs/lucid-evolution/pull/576) [`dc6ab2e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/dc6ab2e2be80f4774f621a2cc5f7b99e4b4d46de) Thanks [@hadelive](https://github.com/hadelive)! - update awaitTx

## 0.1.88

### Patch Changes

- Updated dependencies [[`9503425`](https://github.com/Anastasia-Labs/lucid-evolution/commit/95034257fb3edda5605a76054fdfc70d51640441)]:
  - @lucid-evolution/utils@0.1.65
  - @lucid-evolution/wallet@0.1.71

## 0.1.87

### Patch Changes

- [#478](https://github.com/Anastasia-Labs/lucid-evolution/pull/478) [`d7bed7f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d7bed7fa15939e852811f5abc7ab928c7c303718) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - improve emulator test structure; update emulator provider; upgrade effect dependency at lucid package

## 0.1.86

### Patch Changes

- Updated dependencies [[`2335ef1`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2335ef101f8a5d2a92324c7fd8536d5d8927531e)]:
  - @lucid-evolution/core-types@0.1.22
  - @lucid-evolution/utils@0.1.64
  - @lucid-evolution/wallet@0.1.70

## 0.1.85

### Patch Changes

- Updated dependencies [[`0342519`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0342519266ca6ff9e96c1e646f7150b78ba095a8)]:
  - @lucid-evolution/utils@0.1.63
  - @lucid-evolution/wallet@0.1.69

## 0.1.84

### Patch Changes

- Updated dependencies [[`59b51f9`](https://github.com/Anastasia-Labs/lucid-evolution/commit/59b51f96f4201d464b91ec44467963789f7b9983)]:
  - @lucid-evolution/utils@0.1.62
  - @lucid-evolution/wallet@0.1.68

## 0.1.83

### Patch Changes

- [#455](https://github.com/Anastasia-Labs/lucid-evolution/pull/455) [`855cc2a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/855cc2a55f4789571cdfa1adaa25948fa49ece30) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - Upgrade kupmios and koios provider

  # Koios

  Before

  ```ts
  const koios = new KoiosProvider("<api-url>");
  ```

  After

  ```ts
  const koios = new KoiosProvider("<koios-api-url>");
  ```

  or

  ```ts
  const koios = new KoiosProvider("<koios-api-url>", "<koios-bearer-token>");
  ```

  # Kupmios

  Before

  ```ts
  const kupmios = new Kupmios("<kupo-api-url>", "<ogmios-api-url>");
  ```

  After

  ```ts
  const kupmios = new Kupmios("<kupo-api-url>", "<ogmios-api-url>", {
    kupoHeader: { "dmtr-api-key": "<kupo-api-key>" },
    ogmiosHeader: { "dmtr-api-key": "<ogmios-api-key>" },
  });
  ```

## 0.1.82

### Patch Changes

- Updated dependencies [[`9e8cfc6`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9e8cfc6c47fb3d6e45f397f944321c2fe5cf610a)]:
  - @lucid-evolution/utils@0.1.61
  - @lucid-evolution/wallet@0.1.67

## 0.1.81

### Patch Changes

- Updated dependencies [[`8622e93`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8622e93a002c4e9bc797d9e2e5d6804f573d1261), [`dd3bd77`](https://github.com/Anastasia-Labs/lucid-evolution/commit/dd3bd772f59fc774c32b140e1e06314df2c69e4b)]:
  - @lucid-evolution/wallet@0.1.66
  - @lucid-evolution/utils@0.1.60

## 0.1.80

### Patch Changes

- [#436](https://github.com/Anastasia-Labs/lucid-evolution/pull/436) [`6844e1e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6844e1ebc5f2bdb2ef7987d67e926cb8f4d8d427) Thanks [@hadelive](https://github.com/hadelive)! - minimum fee used in collateral calc

## 0.1.79

### Patch Changes

- [#433](https://github.com/Anastasia-Labs/lucid-evolution/pull/433) [`4e01e51`](https://github.com/Anastasia-Labs/lucid-evolution/commit/4e01e51b2afba34d3ef1d089722a1294c7f253bc) Thanks [@kozer](https://github.com/kozer)! - fix koios submit tx

## 0.1.78

### Patch Changes

- [#431](https://github.com/Anastasia-Labs/lucid-evolution/pull/431) [`87dbc3a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/87dbc3a93c2181ec26f984ac6e5bb73b6e1553c5) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - koios error message; upgrade pnpm to version 9

## 0.1.77

### Patch Changes

- [#423](https://github.com/Anastasia-Labs/lucid-evolution/pull/423) [`d51efd2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d51efd29f9b8637b9ec05e4ee8556451727a3442) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - enforce single encoding for tx evaluation in providerrs; fix blockfrost redeemer labels

- Updated dependencies [[`d51efd2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d51efd29f9b8637b9ec05e4ee8556451727a3442)]:
  - @lucid-evolution/utils@0.1.59
  - @lucid-evolution/wallet@0.1.65

## 0.1.76

### Patch Changes

- [#420](https://github.com/Anastasia-Labs/lucid-evolution/pull/420) [`f8bf954`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f8bf954959518f3dd96837a619cd96c6d3048944) Thanks [@hadelive](https://github.com/hadelive)! - fix double cbor encoding

- Updated dependencies [[`f8bf954`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f8bf954959518f3dd96837a619cd96c6d3048944)]:
  - @lucid-evolution/utils@0.1.58
  - @lucid-evolution/wallet@0.1.64

## 0.1.75

### Patch Changes

- [#418](https://github.com/Anastasia-Labs/lucid-evolution/pull/418) [`45a541f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/45a541ff10fd8ddf21036848c7b67e380e36518f) Thanks [@hadelive](https://github.com/hadelive)! - double cbor encoding

- Updated dependencies [[`45a541f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/45a541ff10fd8ddf21036848c7b67e380e36518f)]:
  - @lucid-evolution/utils@0.1.57
  - @lucid-evolution/wallet@0.1.63

## 0.1.74

### Patch Changes

- [#410](https://github.com/Anastasia-Labs/lucid-evolution/pull/410) [`2ef5e3c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2ef5e3c166799e3d7eeeb642205a33a27ab2c324) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - supports single and double cbor encoding

- Updated dependencies [[`7857343`](https://github.com/Anastasia-Labs/lucid-evolution/commit/785734347e5b4d99a20866f715884f5c7e9a2d0c), [`2ef5e3c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2ef5e3c166799e3d7eeeb642205a33a27ab2c324)]:
  - @lucid-evolution/utils@0.1.56
  - @lucid-evolution/wallet@0.1.62

## 0.1.73

### Patch Changes

- Updated dependencies [[`18c3c4d`](https://github.com/Anastasia-Labs/lucid-evolution/commit/18c3c4d3676fa12d631b177116d93c35896ecea4)]:
  - @lucid-evolution/utils@0.1.55
  - @lucid-evolution/wallet@0.1.61

## 0.1.72

### Patch Changes

- [#402](https://github.com/Anastasia-Labs/lucid-evolution/pull/402) [`f304a79`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f304a798fbc0b48e5005867bea103ce4046608d6) Thanks [@hadelive](https://github.com/hadelive)! - cjs compatible

- Updated dependencies [[`f304a79`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f304a798fbc0b48e5005867bea103ce4046608d6)]:
  - @lucid-evolution/utils@0.1.54
  - @lucid-evolution/wallet@0.1.60

## 0.1.71

### Patch Changes

- [#383](https://github.com/Anastasia-Labs/lucid-evolution/pull/383) [`0baf07f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0baf07fa5c0affadabdc7b8b581d3e4c6260960f) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - Make I/O-bound computations optional by allowing preset protocol parameters during Lucid initialization and preset wallet UTXOs during transaction building. Updated Effect library to the latest version.

- Updated dependencies [[`0baf07f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0baf07fa5c0affadabdc7b8b581d3e4c6260960f)]:
  - @lucid-evolution/utils@0.1.53
  - @lucid-evolution/wallet@0.1.59

## 0.1.70

### Patch Changes

- Updated dependencies [[`ca75789`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ca75789d60316387b08404d25d6181921e3b9c9a)]:
  - @lucid-evolution/utils@0.1.52
  - @lucid-evolution/wallet@0.1.58

## 0.1.69

### Patch Changes

- [#378](https://github.com/Anastasia-Labs/lucid-evolution/pull/378) [`fbb2404`](https://github.com/Anastasia-Labs/lucid-evolution/commit/fbb2404465673d71488a86594640eb5e4246a57d) Thanks [@hadelive](https://github.com/hadelive)! - support map redeemer

## 0.1.68

### Patch Changes

- [#373](https://github.com/Anastasia-Labs/lucid-evolution/pull/373) [`bcea535`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bcea535356fa72e6582d02a4c8aea2cd0e614e42) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - expose CML.Transaction; set constitutionalCommitteeMinSize as optional type schema

## 0.1.67

### Patch Changes

- [#369](https://github.com/Anastasia-Labs/lucid-evolution/pull/369) [`d60c249`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d60c24906fa0133b993185d86d3834a159c79a27) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add retry mechanism to getDatumEffect and getScriptEffect

## 0.1.66

### Patch Changes

- Updated dependencies []:
  - @lucid-evolution/utils@0.1.51
  - @lucid-evolution/wallet@0.1.57

## 0.1.65

### Patch Changes

- Updated dependencies []:
  - @lucid-evolution/utils@0.1.50
  - @lucid-evolution/wallet@0.1.56

## 0.1.64

### Patch Changes

- Updated dependencies []:
  - @lucid-evolution/utils@0.1.49
  - @lucid-evolution/wallet@0.1.55

## 0.1.63

### Patch Changes

- [#337](https://github.com/Anastasia-Labs/lucid-evolution/pull/337) [`ad4e56f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ad4e56f9556e99b6b534dd476ca5fc38f6fcd3d6) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update aiken uplc to 1.1.3; add redeemer utils; update redeemer types

- Updated dependencies [[`ad4e56f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ad4e56f9556e99b6b534dd476ca5fc38f6fcd3d6)]:
  - @lucid-evolution/core-types@0.1.21
  - @lucid-evolution/utils@0.1.48
  - @lucid-evolution/wallet@0.1.54

## 0.1.62

### Patch Changes

- Updated dependencies []:
  - @lucid-evolution/utils@0.1.47
  - @lucid-evolution/wallet@0.1.53

## 0.1.61

### Patch Changes

- [#330](https://github.com/Anastasia-Labs/lucid-evolution/pull/330) [`876fee9`](https://github.com/Anastasia-Labs/lucid-evolution/commit/876fee988089ec56355a68f0279899c1d299b9cc) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix toOgmiosAssets

- Updated dependencies [[`d0ae360`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d0ae360e432822796f8db9e985a894f17bf385b9)]:
  - @lucid-evolution/utils@0.1.46
  - @lucid-evolution/wallet@0.1.52

## 0.1.60

### Patch Changes

- Updated dependencies []:
  - @lucid-evolution/utils@0.1.45
  - @lucid-evolution/wallet@0.1.51

## 0.1.59

### Patch Changes

- [#325](https://github.com/Anastasia-Labs/lucid-evolution/pull/325) [`a85ae4d`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a85ae4d386287359c734b8342f50a5082ecf1625) Thanks [@hadelive](https://github.com/hadelive)! - handle new blockfrost response

## 0.1.58

### Patch Changes

- [#321](https://github.com/Anastasia-Labs/lucid-evolution/pull/321) [`5869fe7`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5869fe7e5f99892988f7f372beae004035e31179) Thanks [@hadelive](https://github.com/hadelive)! - fix register drep required wits

- Updated dependencies [[`5869fe7`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5869fe7e5f99892988f7f372beae004035e31179)]:
  - @lucid-evolution/core-types@0.1.20
  - @lucid-evolution/core-utils@0.1.16
  - @lucid-evolution/wallet@0.1.50
  - @lucid-evolution/utils@0.1.44

## 0.1.57

### Patch Changes

- Updated dependencies [[`93e4784`](https://github.com/Anastasia-Labs/lucid-evolution/commit/93e4784b3397a13b197b04c4de897c455ae62088)]:
  - @lucid-evolution/core-types@0.1.19
  - @lucid-evolution/utils@0.1.43
  - @lucid-evolution/wallet@0.1.49

## 0.1.56

### Patch Changes

- Updated dependencies [[`76af78f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/76af78fedb6a41400bb1204596e0ef39953ce82c)]:
  - @lucid-evolution/wallet@0.1.48

## 0.1.55

### Patch Changes

- [#308](https://github.com/Anastasia-Labs/lucid-evolution/pull/308) [`2afc548`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2afc5485d65c7811a66339daa4c90493026cf51e) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add governance modules

- Updated dependencies [[`2afc548`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2afc5485d65c7811a66339daa4c90493026cf51e)]:
  - @lucid-evolution/core-types@0.1.18
  - @lucid-evolution/wallet@0.1.47
  - @lucid-evolution/utils@0.1.42

## 0.1.54

### Patch Changes

- Updated dependencies [[`8ddb8c0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8ddb8c0381eb4e0a63715a6abd4aeb77bbd3c162), [`020ba4f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/020ba4fc869a8b41480241ced40ff827e837ab31)]:
  - @lucid-evolution/utils@0.1.41
  - @lucid-evolution/wallet@0.1.46

## 0.1.53

### Patch Changes

- [#302](https://github.com/Anastasia-Labs/lucid-evolution/pull/302) [`156c054`](https://github.com/Anastasia-Labs/lucid-evolution/commit/156c0546b15c8ea8d8a8c7c3eb1ba5d78ed60fc1) Thanks [@hadelive](https://github.com/hadelive)! - enable plutusV3

- Updated dependencies [[`156c054`](https://github.com/Anastasia-Labs/lucid-evolution/commit/156c0546b15c8ea8d8a8c7c3eb1ba5d78ed60fc1)]:
  - @lucid-evolution/utils@0.1.40
  - @lucid-evolution/wallet@0.1.45

## 0.1.52

### Patch Changes

- [#298](https://github.com/Anastasia-Labs/lucid-evolution/pull/298) [`22a9c9c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/22a9c9ceda21cad992727e3f46ae5dea89a0fe7e) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update datum serialization to cardano_node_format() (indefinite length notation)

- Updated dependencies [[`22a9c9c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/22a9c9ceda21cad992727e3f46ae5dea89a0fe7e), [`083f991`](https://github.com/Anastasia-Labs/lucid-evolution/commit/083f991af49b1dcfe51267bf186db5100136de1d)]:
  - @lucid-evolution/core-types@0.1.17
  - @lucid-evolution/core-utils@0.1.15
  - @lucid-evolution/wallet@0.1.44
  - @lucid-evolution/utils@0.1.39

## 0.1.51

### Patch Changes

- [#293](https://github.com/Anastasia-Labs/lucid-evolution/pull/293) [`9a4f765`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9a4f7656c4f172ce0487a2c7b453a56cb9883921) Thanks [@hadelive](https://github.com/hadelive)! - feat: support reference native script

## 0.1.50

### Patch Changes

- [#291](https://github.com/Anastasia-Labs/lucid-evolution/pull/291) [`6225208`](https://github.com/Anastasia-Labs/lucid-evolution/commit/62252086fb6d2adbecf56ec94da8b6d7c8a63e08) Thanks [@hadelive](https://github.com/hadelive)! - fix maestro protocol params

## 0.1.49

### Patch Changes

- [#282](https://github.com/Anastasia-Labs/lucid-evolution/pull/282) [`8c76538`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8c76538d3d64fc2698d858b1d6c5beaaeb594162) Thanks [@hadelive](https://github.com/hadelive)! - fix maestro plutus v3 cost models

## 0.1.48

### Patch Changes

- [#285](https://github.com/Anastasia-Labs/lucid-evolution/pull/285) [`59a15c8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/59a15c83e16c1bf22a44e1e05ff7480ef39cb631) Thanks [@hadelive](https://github.com/hadelive)! - bump cml to 6.0.1-2

- Updated dependencies [[`59a15c8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/59a15c83e16c1bf22a44e1e05ff7480ef39cb631)]:
  - @lucid-evolution/core-types@0.1.16
  - @lucid-evolution/core-utils@0.1.14
  - @lucid-evolution/wallet@0.1.43
  - @lucid-evolution/utils@0.1.38

## 0.1.47

### Patch Changes

- [#273](https://github.com/Anastasia-Labs/lucid-evolution/pull/273) [`f119e2f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f119e2f64c3d5869f9a2b44832f267c45a6567e0) Thanks [@hadelive](https://github.com/hadelive)! - fix sellect wallet from private key

- Updated dependencies [[`f119e2f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f119e2f64c3d5869f9a2b44832f267c45a6567e0)]:
  - @lucid-evolution/wallet@0.1.42

## 0.1.46

### Patch Changes

- [#268](https://github.com/Anastasia-Labs/lucid-evolution/pull/268) [`f8f905a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f8f905aeda20b30a03ba69e4b062a80a7a5be7de) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update providers structure and improve side effects

- Updated dependencies [[`f8f905a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f8f905aeda20b30a03ba69e4b062a80a7a5be7de)]:
  - @lucid-evolution/core-types@0.1.15
  - @lucid-evolution/utils@0.1.37
  - @lucid-evolution/wallet@0.1.41

## 0.1.45

### Patch Changes

- [#258](https://github.com/Anastasia-Labs/lucid-evolution/pull/258) [`8372b50`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8372b50972bd99d5cfe122ebb0bfb98908484e0d) Thanks [@hadelive](https://github.com/hadelive)! - fix emulator submitTx function

- Updated dependencies [[`8372b50`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8372b50972bd99d5cfe122ebb0bfb98908484e0d)]:
  - @lucid-evolution/core-types@0.1.14
  - @lucid-evolution/utils@0.1.36
  - @lucid-evolution/wallet@0.1.40

## 0.1.44

### Patch Changes

- [#226](https://github.com/Anastasia-Labs/lucid-evolution/pull/226) [`344b8cb`](https://github.com/Anastasia-Labs/lucid-evolution/commit/344b8cbf376d59fd1b6fbf9a17ab892559bf325f) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix applyParamsToScript; normalize providers test; fix evaluateTx for spent transacions; fix kupmios awaitTx

- Updated dependencies [[`344b8cb`](https://github.com/Anastasia-Labs/lucid-evolution/commit/344b8cbf376d59fd1b6fbf9a17ab892559bf325f)]:
  - @lucid-evolution/utils@0.1.35
  - @lucid-evolution/wallet@0.1.39

## 0.1.43

### Patch Changes

- Updated dependencies [[`803086b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/803086be99793f334b8c82eb2edd739b3e57ba37)]:
  - @lucid-evolution/utils@0.1.34
  - @lucid-evolution/wallet@0.1.38

## 0.1.42

### Patch Changes

- [#225](https://github.com/Anastasia-Labs/lucid-evolution/pull/225) [`7c25501`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7c25501e5f11af8d4a1b2e36d3430bf638cb1eed) Thanks [@hadelive](https://github.com/hadelive)! - support conway un_reg cert

- Updated dependencies [[`7c25501`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7c25501e5f11af8d4a1b2e36d3430bf638cb1eed)]:
  - @lucid-evolution/core-utils@0.1.13
  - @lucid-evolution/wallet@0.1.37
  - @lucid-evolution/utils@0.1.33

## 0.1.41

### Patch Changes

- [#190](https://github.com/Anastasia-Labs/lucid-evolution/pull/190) [`aec1ccd`](https://github.com/Anastasia-Labs/lucid-evolution/commit/aec1ccd7659e17c07b677f1649977590b830c6bc) Thanks [@hadelive](https://github.com/hadelive)! - add evaludateTx function

- Updated dependencies [[`aec1ccd`](https://github.com/Anastasia-Labs/lucid-evolution/commit/aec1ccd7659e17c07b677f1649977590b830c6bc), [`3fa5522`](https://github.com/Anastasia-Labs/lucid-evolution/commit/3fa55226d7dc182a1515cb034744a3b4343c3c33), [`18dea56`](https://github.com/Anastasia-Labs/lucid-evolution/commit/18dea561759ad569e02af252a89c774e53b74dd7)]:
  - @lucid-evolution/core-types@0.1.13
  - @lucid-evolution/wallet@0.1.36
  - @lucid-evolution/core-utils@0.1.12
  - @lucid-evolution/utils@0.1.32

## 0.1.40

### Patch Changes

- Updated dependencies []:
  - @lucid-evolution/utils@0.1.31
  - @lucid-evolution/wallet@0.1.35

## 0.1.39

### Patch Changes

- Updated dependencies [[`f99d031`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f99d031bd6ccbeffddd01e3ebf869a04978ba4e6)]:
  - @lucid-evolution/core-utils@0.1.11
  - @lucid-evolution/utils@0.1.30
  - @lucid-evolution/wallet@0.1.34

## 0.1.38

### Patch Changes

- Updated dependencies [[`10d9f80`](https://github.com/Anastasia-Labs/lucid-evolution/commit/10d9f80695928675061fc15b9b18b1c93fb9bb4f), [`bf2341f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bf2341f5a5d541fe2ca468fa512e009ab32a1346)]:
  - @lucid-evolution/wallet@0.1.33
  - @lucid-evolution/utils@0.1.29
  - @lucid-evolution/core-utils@0.1.10

## 0.1.37

### Patch Changes

- Updated dependencies [[`b4d379c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/b4d379c3429c85468c5137b0d828da0b16fe331f)]:
  - @lucid-evolution/wallet@0.1.32

## 0.1.36

### Patch Changes

- [#195](https://github.com/Anastasia-Labs/lucid-evolution/pull/195) [`e281b5b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e281b5bfe5da9a02e3cda35668c3a3eb18f20092) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add refscript fee to preview

- Updated dependencies [[`e281b5b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e281b5bfe5da9a02e3cda35668c3a3eb18f20092)]:
  - @lucid-evolution/core-types@0.1.12
  - @lucid-evolution/core-utils@0.1.9
  - @lucid-evolution/wallet@0.1.31
  - @lucid-evolution/utils@0.1.28

## 0.1.35

### Patch Changes

- [#155](https://github.com/Anastasia-Labs/lucid-evolution/pull/155) [`5933bce`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5933bced0cc75cb4330439d8a4f8f46ae7a04a50) Thanks [@hadelive](https://github.com/hadelive)! - Add emulator provider

- Updated dependencies [[`5933bce`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5933bced0cc75cb4330439d8a4f8f46ae7a04a50)]:
  - @lucid-evolution/wallet@0.1.30

## 0.1.34

### Patch Changes

- [#183](https://github.com/Anastasia-Labs/lucid-evolution/pull/183) [`8ab1875`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8ab187531e496bd764651328088e99fc09304ca3) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - cleanup tsconfig.json files, use base.json from typescript-config package as extends property

- Updated dependencies [[`8ab1875`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8ab187531e496bd764651328088e99fc09304ca3)]:
  - @lucid-evolution/core-types@0.1.11
  - @lucid-evolution/core-utils@0.1.8
  - @lucid-evolution/utils@0.1.27

## 0.1.33

### Patch Changes

- Updated dependencies [[`6282481`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6282481a2183cfa1a3deec025552d7432cb35869)]:
  - @lucid-evolution/core-types@0.1.10
  - @lucid-evolution/utils@0.1.26

## 0.1.32

### Patch Changes

- Updated dependencies []:
  - @lucid-evolution/utils@0.1.25

## 0.1.31

### Patch Changes

- [#174](https://github.com/Anastasia-Labs/lucid-evolution/pull/174) [`f86b74a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f86b74a7a5489012e717b1247771b527f21be424) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - refactor error messages and constructor

- Updated dependencies [[`f794a5b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f794a5bbec7d1ae39135495827ccca91e9ac9da6)]:
  - @lucid-evolution/utils@0.1.24

## 0.1.30

### Patch Changes

- [#168](https://github.com/Anastasia-Labs/lucid-evolution/pull/168) [`26dc344`](https://github.com/Anastasia-Labs/lucid-evolution/commit/26dc34466e74a8af6b6952dcd705d6f67f9660d0) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - Changes

  - Add kupos and ogmios schemas
  - Support jsonrpc v2
  - Effectful http request
  - Remove websocket from ogmios, use http post instead.
  - Support for ogmios v6
  - Support for kupo 2.8.0

- Updated dependencies []:
  - @lucid-evolution/utils@0.1.23

## 0.1.29

### Patch Changes

- Updated dependencies [[`7a8956f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7a8956f95a4ae08e520a8a5f0b0ea4a3eabe869a)]:
  - @lucid-evolution/core-types@0.1.9
  - @lucid-evolution/utils@0.1.22

## 0.1.28

### Patch Changes

- Updated dependencies [[`e63c233`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e63c2334a86a50c3ff9e95a142a9299ed76059a3)]:
  - @lucid-evolution/utils@0.1.21

## 0.1.27

### Patch Changes

- [#144](https://github.com/Anastasia-Labs/lucid-evolution/pull/144) [`ed554c4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ed554c45ed4664568af31a6c1cecb2eb5464cab5) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add metadata endpoint

- Updated dependencies [[`ed554c4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ed554c45ed4664568af31a6c1cecb2eb5464cab5)]:
  - @lucid-evolution/core-types@0.1.8
  - @lucid-evolution/core-utils@0.1.7
  - @lucid-evolution/utils@0.1.20

## 0.1.26

### Patch Changes

- Updated dependencies [[`5760851`](https://github.com/Anastasia-Labs/lucid-evolution/commit/57608517cd86e8e72b577fc34f5ae0d3d37f9a74)]:
  - @lucid-evolution/utils@0.1.19

## 0.1.25

### Patch Changes

- [#141](https://github.com/Anastasia-Labs/lucid-evolution/pull/141) [`eef3d42`](https://github.com/Anastasia-Labs/lucid-evolution/commit/eef3d421b4cdf12638169ece49e4c00fce6e3356) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - Transaction chaining is a feature that allows to chain multiple transactions in one block , the endpoint chain() allows to accomplish this by returning a tuple with three elements:

  1. **newWalletInputs**: This includes all UTXOs that were not spent in the transaction and the new wallet UTXOs derived from the output transaction.
  2. **derivedOutputs**: The derived outputs extracted from the completed transaction.
  3. **tx**: The new transaction that is ready to be submitted.

  ```
    const [newWalletInputs, derivedOutputs, tx] = await user
      .newTx()
      .pay.ToAddressWithData(
        contractAddress,
        {
          kind: "inline",
          value: datum,
        },
        { lovelace: 10_000_000n }
      )
      .chain();

      const signed = await tx.sign.withWallet().complete();
      const txHash = await signed.submit();
  ```

  To construct a new transaction using tx chaining, the UTXOs belonging to the wallet must be overridden. This is necessary because these UTXOs are not yet recorded on the blockchain.

  ```
  user.overrideUTxOs(newWalletInputs);
  ```

  This function updates the wallet's UTXOs to set the new ones, ensuring the next transaction chaining can be constructed correctly.

- Updated dependencies [[`eef3d42`](https://github.com/Anastasia-Labs/lucid-evolution/commit/eef3d421b4cdf12638169ece49e4c00fce6e3356)]:
  - @lucid-evolution/core-types@0.1.7
  - @lucid-evolution/utils@0.1.18

## 0.1.24

### Patch Changes

- [#136](https://github.com/Anastasia-Labs/lucid-evolution/pull/136) [`c35f159`](https://github.com/Anastasia-Labs/lucid-evolution/commit/c35f159e0446b53fb6f91494b4c0da6587dcf32b) Thanks [@nikhils9](https://github.com/nikhils9)! - Coin selection fixes and few updates

- Updated dependencies [[`c35f159`](https://github.com/Anastasia-Labs/lucid-evolution/commit/c35f159e0446b53fb6f91494b4c0da6587dcf32b)]:
  - @lucid-evolution/utils@0.1.17

## 0.1.23

### Patch Changes

- Updated dependencies [[`aeb4bba`](https://github.com/Anastasia-Labs/lucid-evolution/commit/aeb4bba266fdeab1e47d3911413f30e749bfe564)]:
  - @lucid-evolution/utils@0.1.16

## 0.1.22

### Patch Changes

- [#134](https://github.com/Anastasia-Labs/lucid-evolution/pull/134) [`e1d5aca`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e1d5aca2c92d6da0bc5bb11776eec7677a56d03a) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix koios schema, improve code structure

## 0.1.21

### Patch Changes

- [#131](https://github.com/Anastasia-Labs/lucid-evolution/pull/131) [`47ca9e2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/47ca9e2227d33b572a011917a3178c8b520a8f98) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix provider schema

## 0.1.20

### Patch Changes

- [#128](https://github.com/Anastasia-Labs/lucid-evolution/pull/128) [`1e73c40`](https://github.com/Anastasia-Labs/lucid-evolution/commit/1e73c4098eb0b38f597c9b772f1470333e9dc011) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add Koios provider

## 0.1.19

### Patch Changes

- Updated dependencies [[`11eb043`](https://github.com/Anastasia-Labs/lucid-evolution/commit/11eb043bb7ecf2b0913c6edc1642c7b50808cab5)]:
  - @lucid-evolution/utils@0.1.15

## 0.1.18

### Patch Changes

- Updated dependencies [[`25b0416`](https://github.com/Anastasia-Labs/lucid-evolution/commit/25b0416e597edb44bf160c1d3086041b7b4117ff)]:
  - @lucid-evolution/utils@0.1.14

## 0.1.17

### Patch Changes

- Updated dependencies [[`a84ac5f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a84ac5f8dcaf699fa5e19ec55b9716a881d649bd)]:
  - @lucid-evolution/utils@0.1.13

## 0.1.16

### Patch Changes

- Updated dependencies [[`d0446f2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d0446f2e2ce9d91e6e514cba97c9ba101c83b66b)]:
  - @lucid-evolution/utils@0.1.12

## 0.1.15

### Patch Changes

- Updated dependencies [[`a5cfe27`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a5cfe27dce663f84d07cd0e18ff7f011612e0d59)]:
  - @lucid-evolution/utils@0.1.11

## 0.1.14

### Patch Changes

- Updated dependencies [[`d3268d5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d3268d5886cae2c5619ed409ec53458b1fbd426f)]:
  - @lucid-evolution/utils@0.1.10

## 0.1.13

### Patch Changes

- [#105](https://github.com/Anastasia-Labs/lucid-evolution/pull/105) [`042a0c0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/042a0c0fa1cbea24b3410b2bd319d6e54cfb449f) Thanks [@caike](https://github.com/caike)! - Fix submitTx call to Ogmios

## 0.1.12

### Patch Changes

- [#94](https://github.com/Anastasia-Labs/lucid-evolution/pull/94) [`1f4f989`](https://github.com/Anastasia-Labs/lucid-evolution/commit/1f4f9896b0d27520ea8892b2e9925bd7b0311425) Thanks [@caike](https://github.com/caike)! - Fix Ogmios protocol params

## 0.1.11

### Patch Changes

- [#91](https://github.com/Anastasia-Labs/lucid-evolution/pull/91) [`05a492f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/05a492ff90199758088bcc6536cc62f5f85040a8) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add browser support

- Updated dependencies [[`05a492f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/05a492ff90199758088bcc6536cc62f5f85040a8)]:
  - @lucid-evolution/core-types@0.1.6
  - @lucid-evolution/core-utils@0.1.6
  - @lucid-evolution/utils@0.1.9

## 0.1.10

### Patch Changes

- [#86](https://github.com/Anastasia-Labs/lucid-evolution/pull/86) [`6eacab5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6eacab5c108485877879a2deffd2f8a1369ac172) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - - fix: use TransactionOutputBuilder.() instead of TransactionOutput.new()
  - test: enable all preprod tests
  - test: update test
  - refactor: code structure
  - test: add hello contract test using retry implementation
- Updated dependencies [[`6eacab5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6eacab5c108485877879a2deffd2f8a1369ac172), [`a8abb5d`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a8abb5df4b6d233e314a36f0948c95ab15f784bb)]:
  - @lucid-evolution/utils@0.1.8

## 0.1.9

### Patch Changes

- [#84](https://github.com/Anastasia-Labs/lucid-evolution/pull/84) [`2fb5635`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2fb56356fbdfc41c5dc7328456559c8aaf8dbf15) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - - refactor: fetch wallet utxos only once
  - refactor: change code structure
  - refactor: move CML to core file
  - refactor: set core file for CML lib
  - build(upgrade): bump packages version
- Updated dependencies [[`2fb5635`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2fb56356fbdfc41c5dc7328456559c8aaf8dbf15)]:
  - @lucid-evolution/core-types@0.1.5
  - @lucid-evolution/core-utils@0.1.5
  - @lucid-evolution/utils@0.1.7

## 0.1.8

### Patch Changes

- [#82](https://github.com/Anastasia-Labs/lucid-evolution/pull/82) [`30cec9b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/30cec9b9f07ef8fbe478d67ef8d42b2aa841efb3) Thanks [@caike](https://github.com/caike)! - Fix Kupmios getDelegation call to Ogmios

## 0.1.7

### Patch Changes

- [#78](https://github.com/Anastasia-Labs/lucid-evolution/pull/78) [`73f7090`](https://github.com/Anastasia-Labs/lucid-evolution/commit/73f7090bf7571f595ce202d11552b62dac0c3028) Thanks [@caike](https://github.com/caike)! - Fix Kupmios provider errors on protocol params

## 0.1.6

### Patch Changes

- [#76](https://github.com/Anastasia-Labs/lucid-evolution/pull/76) [`ed27a6f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ed27a6fe707767dfc9332e242a8af939fc286db2) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - bump versions

- Updated dependencies [[`ed27a6f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ed27a6fe707767dfc9332e242a8af939fc286db2)]:
  - @lucid-evolution/utils@0.1.6

## 0.1.5

### Patch Changes

- [#72](https://github.com/Anastasia-Labs/lucid-evolution/pull/72) [`459df3e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/459df3e95fd55ccdf48fc9cd63e850c053d2f470) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - bump all packages

- Updated dependencies [[`459df3e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/459df3e95fd55ccdf48fc9cd63e850c053d2f470)]:
  - @lucid-evolution/core-types@0.1.4
  - @lucid-evolution/core-utils@0.1.4
  - @lucid-evolution/utils@0.1.5

## 0.1.4

### Patch Changes

- Updated dependencies [[`bcda3fc`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bcda3fc3ca9dc13e93ef95929af2fe6fd0937e60)]:
  - @lucid-evolution/utils@0.1.4

## 0.1.3

### Patch Changes

- [#49](https://github.com/Anastasia-Labs/lucid-evolution/pull/49) [`484a3c6`](https://github.com/Anastasia-Labs/lucid-evolution/commit/484a3c6bf273cedc0aa914eccebb4d78d633bdf4) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - - bump CMl version 5.2
  - remove toCMLTransactionHash , use CML.hash_transaction which is the fixed function from CML 5.2
- Updated dependencies [[`484a3c6`](https://github.com/Anastasia-Labs/lucid-evolution/commit/484a3c6bf273cedc0aa914eccebb4d78d633bdf4)]:
  - @lucid-evolution/core-types@0.1.3
  - @lucid-evolution/core-utils@0.1.3
  - @lucid-evolution/utils@0.1.3

## 0.1.2

### Patch Changes

- [#47](https://github.com/Anastasia-Labs/lucid-evolution/pull/47) [`67b178b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/67b178be520f53fe6901cac2c8573170408f861a) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - move key packages to dependencies

- Updated dependencies [[`67b178b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/67b178be520f53fe6901cac2c8573170408f861a)]:
  - @lucid-evolution/core-types@0.1.2
  - @lucid-evolution/core-utils@0.1.2
  - @lucid-evolution/utils@0.1.2

## 0.1.1

### Patch Changes

- [#45](https://github.com/Anastasia-Labs/lucid-evolution/pull/45) [`0f2e140`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0f2e1404e4a476b5003f2937c01943ffd536fbd4) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add dual export

## 0.1.0

### Minor Changes

- [#36](https://github.com/Anastasia-Labs/lucid-evolution/pull/36) [`fea08c4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/fea08c44cdc52e58ed7a20ab4dc2566e708e8a21) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix building
