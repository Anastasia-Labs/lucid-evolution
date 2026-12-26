# @lucid-evolution/lucid

## 0.8.10

### Patch Changes

- Updated dependencies [[`cb5b4f6`](https://github.com/Anastasia-Labs/lucid-evolution/commit/cb5b4f6675646931f6b8ca5ef80c5c498459dc55)]:
  - @lucid-evolution/cml@0.1.3
  - @lucid-evolution/wallet@0.4.9
  - @lucid-evolution/core-types@0.5.3
  - @lucid-evolution/core-utils@0.2.3
  - @lucid-evolution/plutus@0.2.3
  - @lucid-evolution/provider@0.4.9
  - @lucid-evolution/sign_data@0.2.3
  - @lucid-evolution/tx-graph@0.1.9
  - @lucid-evolution/utils@0.3.1

## 0.8.9

### Patch Changes

- Updated dependencies [[`659c1e8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/659c1e8e7a39c1786194aa046d0e4bda3143c8f2)]:
  - @lucid-evolution/utils@0.3.0
  - @lucid-evolution/provider@0.4.8
  - @lucid-evolution/tx-graph@0.1.8
  - @lucid-evolution/wallet@0.4.8

## 0.8.8

### Patch Changes

- Updated dependencies [[`a1e17b8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a1e17b878940bdb1a2f80d68300ec5276d88c85f)]:
  - @lucid-evolution/uplc@0.5.3
  - @lucid-evolution/utils@0.2.7
  - @lucid-evolution/provider@0.4.7
  - @lucid-evolution/tx-graph@0.1.7
  - @lucid-evolution/wallet@0.4.7

## 0.8.7

### Patch Changes

- Updated dependencies [[`f2c178c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f2c178c9ec345f64b94dcb48e4f72d8e44f28f70)]:
  - @lucid-evolution/uplc@0.5.2
  - @lucid-evolution/utils@0.2.6
  - @lucid-evolution/provider@0.4.6
  - @lucid-evolution/tx-graph@0.1.6
  - @lucid-evolution/wallet@0.4.6

## 0.8.6

### Patch Changes

- Updated dependencies [[`6b7264c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6b7264c5d78263e39a7c4df07ad095af5f43b9cc)]:
  - @lucid-evolution/uplc@0.5.1
  - @lucid-evolution/utils@0.2.5
  - @lucid-evolution/provider@0.4.5
  - @lucid-evolution/tx-graph@0.1.5
  - @lucid-evolution/wallet@0.4.5

## 0.8.5

### Patch Changes

- Updated dependencies [[`863dc73`](https://github.com/Anastasia-Labs/lucid-evolution/commit/863dc73c66fa0297c1d6b3a15dfaa6d8f89f360d), [`9bee0d5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9bee0d54036b8cb8a765c2ea3bb5c44b3a9ed4a2), [`05bcd09`](https://github.com/Anastasia-Labs/lucid-evolution/commit/05bcd092ad9da63939a37eabc2bd7204ac85401c)]:
  - @lucid-evolution/uplc@0.5.0
  - @lucid-evolution/utils@0.2.4
  - @lucid-evolution/provider@0.4.4
  - @lucid-evolution/tx-graph@0.1.4
  - @lucid-evolution/wallet@0.4.4

## 0.8.4

### Patch Changes

- [#763](https://github.com/Anastasia-Labs/lucid-evolution/pull/763) [`19249ec`](https://github.com/Anastasia-Labs/lucid-evolution/commit/19249eccd99216e338781d8ed68e401949844333) Thanks [@colll78](https://github.com/colll78)! - Coin selection in `complete()` now counts certificate and proposal deposits (stake registration, combined registration and delegation, DRep registration, pool registration, governance proposals) and credits deposit refunds and reward withdrawals. Before, it selected inputs for the outputs and the fee only, so a registration whose deposit was larger than the selected inputs failed with `UTxO Balance Insufficient` even when the wallet held enough, and a deregistration or withdrawal selected more inputs than it needed. A transaction whose refunds or withdrawals cover everything still spends one wallet input.

## 0.8.3

### Patch Changes

- Updated dependencies [[`b1c15de`](https://github.com/Anastasia-Labs/lucid-evolution/commit/b1c15dea1c18e45ba2c6a10d4f3117552d6671e5)]:
  - @lucid-evolution/cml@0.1.2
  - @lucid-evolution/plutus@0.2.2
  - @lucid-evolution/core-types@0.5.2
  - @lucid-evolution/core-utils@0.2.2
  - @lucid-evolution/provider@0.4.3
  - @lucid-evolution/sign_data@0.2.2
  - @lucid-evolution/tx-graph@0.1.3
  - @lucid-evolution/utils@0.2.3
  - @lucid-evolution/wallet@0.4.3

## 0.8.2

### Patch Changes

- Updated dependencies [[`ae71a45`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ae71a459717eef04d148648f49500523f927702a)]:
  - @lucid-evolution/uplc@0.4.0
  - @lucid-evolution/utils@0.2.2
  - @lucid-evolution/provider@0.4.2
  - @lucid-evolution/tx-graph@0.1.2
  - @lucid-evolution/wallet@0.4.2

## 0.8.1

### Patch Changes

- [#757](https://github.com/Anastasia-Labs/lucid-evolution/pull/757) [`e6ccf1e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e6ccf1e95597c9c4c2fb59623791346dfcb6432b) Thanks [@colll78](https://github.com/colll78)! - `setMinFee(fee)` now sets the fee to exactly `fee` when completion adds a change output, as long as `fee` is at least the ledger fee; the change output pays the difference. Before, the change output's own fee (about 2,860 lovelace for an ada-only change output) was added on top, so the fee came out higher than requested. Scripts that check the transaction fee see the same fee during evaluation. When `fee` is below the ledger fee, the ledger fee is charged, as before.

- [#755](https://github.com/Anastasia-Labs/lucid-evolution/pull/755) [`ebb5f33`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ebb5f3391335e0c91e2d46b4978738eb333293bc) Thanks [@colll78](https://github.com/colll78)! - Speed up importing Lucid, building transactions and running the emulator without changing the transactions built. Effect modules are imported by path, and DRep ids are parsed without loading `@cardano-sdk/core`, so importing Lucid takes about 430 ms instead of about 515 ms. Canonicalising a transaction is a single CML call (`Transaction.to_canonical_keeping_plutus_data`), about four times faster. Plutus schemas are built without cloning nested schemas. On Node, the emulator verifies vkey witnesses with the native Ed25519 (about three times faster), seed wallets derive their root key with the native PBKDF2, and hex is encoded and decoded with the native codec; other runtimes keep the existing code. In a benchmark of 24 transaction shapes, the geometric mean time to build a transaction fell by about a quarter (2.9 to 2.1 ms). Most of that is for wallets that hold many tokens, which take about 39% less time, and where simple payments and mints build about twice as fast; for an ada-only wallet the gain is about 12%. CML sizes packed change and output fees without rebuilding the transaction, hashes the keys of its maps (policy ids, asset names and the like) with foldhash instead of SipHash, and has a new `TransactionBuilder.has_redeemers`, so Lucid no longer builds a draft just to check for redeemers.

  `@lucid-evolution/utils` now depends on `@scure/base` for bech32, and `@cardano-sdk/core` is only a development dependency, used by its tests.

- Updated dependencies [[`bd0591b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bd0591b0d3ae5424464f5f3082c7ab7d5b45614b), [`ebb5f33`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ebb5f3391335e0c91e2d46b4978738eb333293bc)]:
  - @lucid-evolution/utils@0.2.1
  - @lucid-evolution/cml@0.1.1
  - @lucid-evolution/core-utils@0.2.1
  - @lucid-evolution/plutus@0.2.1
  - @lucid-evolution/provider@0.4.1
  - @lucid-evolution/wallet@0.4.1
  - @lucid-evolution/tx-graph@0.1.1
  - @lucid-evolution/core-types@0.5.1
  - @lucid-evolution/sign_data@0.2.1

## 0.8.0

### Minor Changes

- [#752](https://github.com/Anastasia-Labs/lucid-evolution/pull/752) [`544ae00`](https://github.com/Anastasia-Labs/lucid-evolution/commit/544ae00309186ec335500c308078254594f4bcc0) Thanks [@colll78](https://github.com/colll78)! - Vendor cardano-multiplatform-lib as `@lucid-evolution/cml` and depend on it instead of `@anastasia-labs/cardano-multiplatform-lib-nodejs` and `-browser`. The API is unchanged. The Node build's wasm shadow stack is raised to 16 MiB so deeply nested Plutus data decodes; the browser build keeps the 1 MiB stack. Import CML from `@lucid-evolution/lucid` (or `@lucid-evolution/cml`): objects created by a separately installed `@anastasia-labs` CML belong to another wasm instance and cannot be passed to Lucid.

### Patch Changes

- [#752](https://github.com/Anastasia-Labs/lucid-evolution/pull/752) [`544ae00`](https://github.com/Anastasia-Labs/lucid-evolution/commit/544ae00309186ec335500c308078254594f4bcc0) Thanks [@colll78](https://github.com/colll78)! - Make `complete()` faster for script transactions without changing the transactions it builds: CML no longer deep-copies the transaction builder to estimate fees, UTxO outputs are converted once per completion, coin selection builds its errors only on failure, and the Node build of CML is compiled for speed. A transaction spending 16 script UTxOs with 7.5 KB inline datums completes in about 16 ms instead of about 59 ms, and one with 300-integer datums in about 7 ms instead of about 17 ms.

- Updated dependencies [[`544ae00`](https://github.com/Anastasia-Labs/lucid-evolution/commit/544ae00309186ec335500c308078254594f4bcc0), [`544ae00`](https://github.com/Anastasia-Labs/lucid-evolution/commit/544ae00309186ec335500c308078254594f4bcc0)]:
  - @lucid-evolution/cml@0.1.0
  - @lucid-evolution/utils@0.2.0
  - @lucid-evolution/core-types@0.5.0
  - @lucid-evolution/core-utils@0.2.0
  - @lucid-evolution/plutus@0.2.0
  - @lucid-evolution/provider@0.4.0
  - @lucid-evolution/sign_data@0.2.0
  - @lucid-evolution/tx-graph@0.1.0
  - @lucid-evolution/wallet@0.4.0

## 0.7.0

### Minor Changes

- [#747](https://github.com/Anastasia-Labs/lucid-evolution/pull/747) [`1068b3a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/1068b3a1004af7d4a4670e7216b479ed526f37dd) Thanks [@colll78](https://github.com/colll78)! - Remove Maestro provider (Maestro has shut down its Cardano API).

  The `Maestro` class and its `MaestroConfig` / `MaestroSupportedNetworks` types are no longer exported from `@lucid-evolution/provider` or re-exported from `@lucid-evolution/lucid`. Use Blockfrost, Koios, Kupmios or a custom `Provider` instead.

- [#744](https://github.com/Anastasia-Labs/lucid-evolution/pull/744) [`636661e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/636661ec7fd9c42d9f9f5be393f961cb1ebf080f) Thanks [@colll78](https://github.com/colll78)! - Add an optional `getCollateral(amount?)` to `Wallet`, and prefer the wallet's own collateral when completing script transactions. A wallet created with `selectWallet.fromAPI` provides it when the CIP-30 wallet implements `getCollateral`, passing the required amount and returning only candidates in the UTxO override when one is set. Candidates are also limited to `presetWalletInputs` when given. If the wallet returns nothing, its candidates cannot cover the collateral, or the call fails, collateral is selected from the wallet's UTxOs as before. A candidate holding exactly the collateral amount in ADA is used without a collateral return.

### Patch Changes

- [#742](https://github.com/Anastasia-Labs/lucid-evolution/pull/742) [`c3e264f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/c3e264fe17c058ef9a8a7b3296ce16fc6b3c74c0) Thanks [@colll78](https://github.com/colll78)! - Ship speed-optimized (`-O3`) and size-optimized (`-Oz`) builds of the evaluator wasm. `@lucid-evolution/uplc` resolves to the speed build on Node, Bun and Deno, where script evaluation is about 25-30% faster, and to the size build (944 KB, unchanged) in browser bundles and edge runtimes. Import `@lucid-evolution/uplc/speed` or `@lucid-evolution/uplc/size` to choose one explicitly. Results, ex-units and errors are identical across builds.

  Lucid exports `makeAikenEvaluator(uplcModule)` so an instance can use a specific build, e.g. `Lucid(provider, network, { evaluator: makeAikenEvaluator(UPLCSize) })`.

- [#749](https://github.com/Anastasia-Labs/lucid-evolution/pull/749) [`f0eb0be`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f0eb0be6b310110cf8c5d3ec9497fd2efd8b7987) Thanks [@colll78](https://github.com/colll78)! - Avoid repeated UPLC evaluations during `complete()` with the built-in evaluator. Each completion now uses one evaluator that returns its last result again for a byte-identical request, so the fee, collateral and delayed-redeemer passes no longer re-run the same evaluation. With `coinSelection: false`, the collateral-free draft is evaluated once (only its fee is used to size collateral) and the final transaction is still evaluated to a fixed point; if the selected collateral does not cover the final fee, `complete()` now fails with a clear error instead of returning a transaction the ledger would reject. Custom and Lucid-configured evaluators are called for every request as before.

- [#749](https://github.com/Anastasia-Labs/lucid-evolution/pull/749) [`0773987`](https://github.com/Anastasia-Labs/lucid-evolution/commit/077398775d351d4de1621c0f8e90bf8fc324c0ff) Thanks [@colll78](https://github.com/colll78)! - The built-in evaluator no longer reuses a UTxO's cached encoding when its assets come in a different order, which the output encoding and the script context follow, so ex-units match an uncached evaluation. It also keeps only the encodings its latest request used, so a long-lived `makeAikenEvaluator()` instance no longer grows with every UTxO it has seen.

- [#749](https://github.com/Anastasia-Labs/lucid-evolution/pull/749) [`5dde913`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5dde9132184e1c077f1306824d751acd7dad4f19) Thanks [@colll78](https://github.com/colll78)! - Size collateral from the final fee. Collateral was sized once from the fee estimate before the final coin selection, collateral input and return, and final ex-units were known, so a completed script transaction could carry less than `collateralPercentage` of its fee (for example with `setMinFee`, expensive scripts, or a large reference-script fee) and be rejected by the ledger. The fee fixed point now tops the collateral up in place as the fee settles, shrinking the collateral return or adding collateral inputs, on every path (with and without coin selection, delayed redeemers, custom and provider evaluators, and wallet-supplied collateral). When adding inputs would exceed `maxCollateralInputs` (or the remaining UTxOs cannot cover the top-up), completion is replayed once with the collateral selected up front at the required amount, so a single larger UTxO can replace several small ones. Initial collateral selection respects the protocol's `maxCollateralInputs` instead of a fixed 3. Completion now fails with a clear error on insufficient collateral (for example when the wallet cannot cover the required collateral) instead of returning an invalid transaction. The emulator now rejects under-collateralised transactions as the ledger does.

- [#749](https://github.com/Anastasia-Labs/lucid-evolution/pull/749) [`7583d72`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7583d72107446cbca8b977cca661758e42d035ec) Thanks [@colll78](https://github.com/colll78)! - Seed wallets find the keys a transaction needs by looking inputs and collateral up in an index of the wallet's UTxOs instead of scanning every UTxO for every input, and `readFrom` checks for already-read UTxOs the same way. With 5000 wallet UTxOs and 200 inputs, finding the signing keys drops from about 6.3 ms to 1.4 ms.

- [#749](https://github.com/Anastasia-Labs/lucid-evolution/pull/749) [`74bc51a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/74bc51a6c5a2fe842569b878a71560bcbaa017d0) Thanks [@colll78](https://github.com/colll78)! - Make `complete()` faster for script transactions. The collateral-free draft is now evaluated once for every completion (with or without coin selection, and in each delayed-redeemer attempt), since its ex-units only feed the fee estimate used for coin selection and collateral; the final transaction is still evaluated to a fixed point. A plain script spend now runs two evaluations instead of three, and a delayed-redeemer spend two instead of three. With `coinSelection: false`, the final-collateral check now applies to custom evaluators as well, and it measures the collateral that was actually selected (so an exact-amount collateral UTxO without a collateral return is accepted).

  Each evaluation also does less work: governance redeemer normalization is skipped when the transaction registered no vote or proposal witnesses, the script data hash finds the used Plutus languages without re-resolving every input, the built-in evaluator receives the transaction as bytes and reuses the CBOR encoding of UTxOs it has already seen, the fixed-point check compares bytes instead of building hex strings, redundant `min_fee` calculations are skipped, and input bookkeeping uses out-ref sets instead of repeated linear scans. Custom evaluators still receive every request in hex as before.

- [#749](https://github.com/Anastasia-Labs/lucid-evolution/pull/749) [`9e2a10a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9e2a10af3ba1570af3a7890b154cb12646cac705) Thanks [@colll78](https://github.com/colll78)! - Stop deserializing and hashing the same script over and over. `validatorToScriptHash` (and with it `mintingPolicyToId`, `validatorToAddress` and `validatorToRewardAddress`), `toScriptRef` and `applyDoubleCborEncoding` remember their results for up to 4096 distinct scripts (64 MiB at most), so `readFrom` with reference scripts, `attach.*` and the actions that delayed completion replays reuse one hash and one decoded copy of each script instead of decoding it from hex on every call. `applyDoubleCborEncoding` now reads the CBOR headers to tell raw, single and double encoded scripts apart rather than trial-decoding the whole script with cbor-x, and returns byte-identical results. A `complete()` that reads six 10 KB PlutusV3 reference scripts and spends one input locked by each is about 35% faster, and about 30% faster when a RedeemerBuilder makes completion replay the actions.

  The new `scriptCborBytes(script)` returns the CBOR bytes CML reads for a script, and `ScriptCache` is the bounded table behind these caches. The emulator uses it for its reference script hashes, which used to be an unbounded `Map` keyed by script text: V8 hashes strings longer than 16383 characters by their length only, so a lookup among many same-length scripts compared each of them in full.

- [#743](https://github.com/Anastasia-Labs/lucid-evolution/pull/743) [`6814732`](https://github.com/Anastasia-Labs/lucid-evolution/commit/681473230b0d9d391951128ba45de897c9cded07) Thanks [@colll78](https://github.com/colll78)! - Keep the original encoding of Plutus data when a transaction is completed or serialized canonically. Canonical CBOR sorts Plutus maps, which changed datum hashes, inline datums and the redeemer values scripts see. Inline datums, witness datums and redeemer data whose value would change now keep their original bytes; all other parts of the transaction are still canonical.

  Delayed redeemers with `setMinFee` now build their bootstrap draft with zero ex-units, so the maximum transaction budget no longer has to fit in the explicit fee before the real redeemers are evaluated.

- [#750](https://github.com/Anastasia-Labs/lucid-evolution/pull/750) [`b95feb8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/b95feb819f9860e7bf8da61118e52db738f4c8e0) Thanks [@colll78](https://github.com/colll78)! - Add an optional `EvaluatorAdapter.evaluateBytes`, the same evaluation as `evaluate` with the transaction as CBOR bytes. Lucid calls it when an adapter has it, skipping the hex round trip. The built-in Aiken evaluator now exposes its bytes path this way instead of through a private symbol.

  The Scalus evaluator implements `evaluateBytes`, keeps the Scalus `Utxo` of each resolved UTxO of its latest request, and returns its last successful result again when the next request is the same, as the built-in evaluator does. A delayed-redeemer completion no longer runs Scalus twice on its repeated final request.

- Updated dependencies [[`c3e264f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/c3e264fe17c058ef9a8a7b3296ce16fc6b3c74c0), [`a05edf1`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a05edf18182eb9ab3bcb383ccbdc71ab36488a61), [`53a7061`](https://github.com/Anastasia-Labs/lucid-evolution/commit/53a706182cf6355ec8345a3f9be01bb128260b62), [`be630b1`](https://github.com/Anastasia-Labs/lucid-evolution/commit/be630b1be2eaafebf8802aaf12e2e8f9988a5c2c), [`7583d72`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7583d72107446cbca8b977cca661758e42d035ec), [`53b85ee`](https://github.com/Anastasia-Labs/lucid-evolution/commit/53b85eef8b82397bc7918faff53cfc01fb3ae81b), [`9e2a10a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9e2a10af3ba1570af3a7890b154cb12646cac705), [`66b728b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/66b728b6222d90b2da76b275d77bb3d5e9eb3b2b), [`5ca7f92`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5ca7f925136d9c8054fe2986b612a8a269f77fa5), [`1068b3a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/1068b3a1004af7d4a4670e7216b479ed526f37dd), [`b95feb8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/b95feb819f9860e7bf8da61118e52db738f4c8e0), [`d89f7e4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d89f7e4bb46bee3a3f782d39ba167b1622dfee62), [`636661e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/636661ec7fd9c42d9f9f5be393f961cb1ebf080f)]:
  - @lucid-evolution/uplc@0.3.0
  - @lucid-evolution/provider@0.3.0
  - @lucid-evolution/wallet@0.3.0
  - @lucid-evolution/utils@0.1.76
  - @lucid-evolution/plutus@0.1.37
  - @lucid-evolution/core-types@0.4.0
  - @lucid-evolution/tx-graph@0.0.8
  - @lucid-evolution/sign_data@0.1.33

## 0.6.7

### Patch Changes

- [#734](https://github.com/Anastasia-Labs/lucid-evolution/pull/734) [`8e693eb`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8e693ebf6eb5f2b3788a13bad5f5d9550ee3b179) Thanks [@jtranq](https://github.com/jtranq)! - Update the Aiken evaluator to 1.1.23 and forward the provider protocol version. Preserve protocol 10 behavior when the version is omitted.

- Updated dependencies [[`8e693eb`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8e693ebf6eb5f2b3788a13bad5f5d9550ee3b179)]:
  - @lucid-evolution/uplc@0.2.24
  - @lucid-evolution/utils@0.1.75
  - @lucid-evolution/provider@0.2.6
  - @lucid-evolution/tx-graph@0.0.7
  - @lucid-evolution/wallet@0.2.3

## 0.6.6

### Patch Changes

- Updated dependencies [[`5119df3`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5119df3120ad77c327363fdb1c43e4e2565d92c6)]:
  - @lucid-evolution/provider@0.2.5
  - @lucid-evolution/tx-graph@0.0.6

## 0.6.5

### Patch Changes

- Updated dependencies [[`deaaac1`](https://github.com/Anastasia-Labs/lucid-evolution/commit/deaaac1dabf004910261def3bcc147c64ed2cb6f), [`31e81d0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/31e81d09a87339fc7a5977f36eab7c8c95fc8ed1)]:
  - @lucid-evolution/provider@0.2.4
  - @lucid-evolution/tx-graph@0.0.6

## 0.6.4

### Patch Changes

- [#730](https://github.com/Anastasia-Labs/lucid-evolution/pull/730) [`225af02`](https://github.com/Anastasia-Labs/lucid-evolution/commit/225af02091fb92b3cab5b8885160c50c2c1b8ee0) Thanks [@colll78](https://github.com/colll78)! - Free the CML wasm objects that transaction building, signing, UTxO conversion, Plutus data serialization, seed-wallet derivation and the emulator create internally instead of leaving them to the wasm-bindgen finalizer. Long-running processes that build many transactions no longer grow the CML wasm memory by hundreds of megabytes before a major GC happens to run the finalizers. Adds `withCMLScope` and `freeCML` to `@lucid-evolution/core-utils`. The emulator's `evaluateTx` now reads the redeemer index with `key.index()` instead of `Number(key.index)`.

- Updated dependencies [[`225af02`](https://github.com/Anastasia-Labs/lucid-evolution/commit/225af02091fb92b3cab5b8885160c50c2c1b8ee0)]:
  - @lucid-evolution/core-utils@0.1.17
  - @lucid-evolution/utils@0.1.74
  - @lucid-evolution/plutus@0.1.36
  - @lucid-evolution/provider@0.2.3
  - @lucid-evolution/wallet@0.2.2
  - @lucid-evolution/sign_data@0.1.32
  - @lucid-evolution/tx-graph@0.0.6

## 0.6.3

### Patch Changes

- Updated dependencies [[`c25e239`](https://github.com/Anastasia-Labs/lucid-evolution/commit/c25e2395f77b9048c45a8013d5db8337e594135a)]:
  - @lucid-evolution/uplc@0.2.23
  - @lucid-evolution/utils@0.1.73
  - @lucid-evolution/provider@0.2.2
  - @lucid-evolution/tx-graph@0.0.5
  - @lucid-evolution/wallet@0.2.1

## 0.6.2

### Patch Changes

- Updated dependencies [[`a327257`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a3272573814059d86ffaa7b007dfdbd12a455f52)]:
  - @lucid-evolution/provider@0.2.1
  - @lucid-evolution/tx-graph@0.0.4

## 0.6.1

### Patch Changes

- [#718](https://github.com/Anastasia-Labs/lucid-evolution/pull/718) [`5079ff4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5079ff47bbc9ae181d699af85246c6d372c50abe) Thanks [@colll78](https://github.com/colll78)! - Accumulate governance actions when `TxBuilder.vote()` is called repeatedly for the same voter instead of retaining only the final action.

## 0.6.0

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
  - @lucid-evolution/provider@0.2.0
  - @lucid-evolution/wallet@0.2.0
  - @lucid-evolution/plutus@0.1.35
  - @lucid-evolution/sign_data@0.1.31
  - @lucid-evolution/tx-graph@0.0.4
  - @lucid-evolution/utils@0.1.72

## 0.5.6

### Patch Changes

- [#712](https://github.com/Anastasia-Labs/lucid-evolution/pull/712) [`0365cc5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0365cc5ef6e683863aa80306fc5ee5fa2407b00f) Thanks [@colll78](https://github.com/colll78)! - Add first-class governance proposal and vote builders with key, native script, PlutusV3, and delayed redeemer support, using Conway ledger indexes for voting and proposing redeemers.

- Updated dependencies [[`0365cc5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0365cc5ef6e683863aa80306fc5ee5fa2407b00f), [`0365cc5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0365cc5ef6e683863aa80306fc5ee5fa2407b00f)]:
  - @lucid-evolution/core-types@0.2.2
  - @lucid-evolution/provider@0.1.97
  - @lucid-evolution/plutus@0.1.34
  - @lucid-evolution/sign_data@0.1.30
  - @lucid-evolution/tx-graph@0.0.3
  - @lucid-evolution/utils@0.1.71
  - @lucid-evolution/wallet@0.1.77

## 0.5.5

### Patch Changes

- Updated dependencies [[`cf9ffe0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/cf9ffe046a39fdd6fd331b2ffd1f83b48a0934e6)]:
  - @lucid-evolution/core-types@0.2.1
  - @lucid-evolution/provider@0.1.96
  - @lucid-evolution/uplc@0.2.22
  - @lucid-evolution/plutus@0.1.33
  - @lucid-evolution/sign_data@0.1.29
  - @lucid-evolution/tx-graph@0.0.2
  - @lucid-evolution/utils@0.1.70
  - @lucid-evolution/wallet@0.1.76

## 0.5.4

### Patch Changes

- [#708](https://github.com/Anastasia-Labs/lucid-evolution/pull/708) [`19758f3`](https://github.com/Anastasia-Labs/lucid-evolution/commit/19758f37445c8b3e16a131dca0ae9aedd4cb9474) Thanks [@colll78](https://github.com/colll78)! - Respect custom minimum fees during phase-two evaluation and re-evaluate script transactions when execution units change the script-visible fee or change outputs.

## 0.5.3

### Patch Changes

- [#705](https://github.com/Anastasia-Labs/lucid-evolution/pull/705) [`6574978`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6574978cfc3c3bb30505ffe8ddd723386e3f9a45) Thanks [@colll78](https://github.com/colll78)! - Refresh the script integrity hash after canonicalizing completed transactions so delayed redeemer completions return transactions with matching canonical witness data.

## 0.5.2

### Patch Changes

- Expose Plutus V3 ScriptContext generation from completed transaction sign builders and verify generated contexts against Aiken ledger ScriptContext serialization.

## 0.5.1

### Patch Changes

- [#700](https://github.com/Anastasia-Labs/lucid-evolution/pull/700) [`f038a37`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f038a37092e94bdba8e51415b9ffd80ca44fcb38) Thanks [@colll78](https://github.com/colll78)! - Add Plutus V3 ScriptContext data schemas and emulator coverage that checks their structure against Aiken's ledger ScriptContext encoding.

## 0.5.0

### Minor Changes

- [#695](https://github.com/Anastasia-Labs/lucid-evolution/pull/695) [`2b1557f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2b1557f3e1df1172da1f4472b92a73249071bd38) Thanks [@colll78](https://github.com/colll78)! - Add pluggable local evaluator adapters for transaction evaluation, keep the built-in Aiken/WASM evaluator as the default local evaluator, and introduce a Scalus-backed evaluator package.

### Patch Changes

- [#695](https://github.com/Anastasia-Labs/lucid-evolution/pull/695) [`2b1557f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2b1557f3e1df1172da1f4472b92a73249071bd38) Thanks [@colll78](https://github.com/colll78)! - Add treasury donation transaction building through `donateToTreasury`, including provider-backed current treasury queries for Blockfrost, Koios, Kupmios/Ogmios, and the emulator.

- Updated dependencies [[`2b1557f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2b1557f3e1df1172da1f4472b92a73249071bd38), [`2b1557f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2b1557f3e1df1172da1f4472b92a73249071bd38)]:
  - @lucid-evolution/core-types@0.2.0
  - @lucid-evolution/provider@0.1.95
  - @lucid-evolution/plutus@0.1.32
  - @lucid-evolution/sign_data@0.1.28
  - @lucid-evolution/tx-graph@0.0.1
  - @lucid-evolution/utils@0.1.69
  - @lucid-evolution/wallet@0.1.75

## 0.4.34

### Patch Changes

- [#693](https://github.com/Anastasia-Labs/lucid-evolution/pull/693) [`92bcf1e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/92bcf1eb91bca2470584f288b60eb171446e17ab) Thanks [@colll78](https://github.com/colll78)! - Add optional certificate redeemer support to `registerStake` and `register.Stake`, using witnessed registration certificates when a redeemer is supplied while preserving the existing witnessless registration path otherwise.

  The emulator now recognizes witnessed stake registration certificates when validating certificate witnesses.

- Updated dependencies [[`92bcf1e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/92bcf1eb91bca2470584f288b60eb171446e17ab)]:
  - @lucid-evolution/provider@0.1.94

## 0.4.33

### Patch Changes

- [#691](https://github.com/Anastasia-Labs/lucid-evolution/pull/691) [`2c267e9`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2c267e99d31dd04073fd222a919b614103dfb16c) Thanks [@colll78](https://github.com/colll78)! - Support `BuildTxWithRedeemer` for certificate transactions, including stake, DRep, delegation, and committee certificate redeemers.

## 0.4.32

### Patch Changes

- [#689](https://github.com/Anastasia-Labs/lucid-evolution/pull/689) [`775c4e9`](https://github.com/Anastasia-Labs/lucid-evolution/commit/775c4e94b1306f440b4170eee07cf63c48c0119f) Thanks [@colll78](https://github.com/colll78)! - Add BuildTxWithRedeemer and RedeemerContext support for constructing redeemers from the finalized transaction context across script interactions.

- Updated dependencies [[`775c4e9`](https://github.com/Anastasia-Labs/lucid-evolution/commit/775c4e94b1306f440b4170eee07cf63c48c0119f)]:
  - @lucid-evolution/core-types@0.1.24
  - @lucid-evolution/plutus@0.1.31
  - @lucid-evolution/provider@0.1.93
  - @lucid-evolution/sign_data@0.1.27
  - @lucid-evolution/utils@0.1.68
  - @lucid-evolution/wallet@0.1.74

## 0.4.31

### Patch Changes

- [`3c2bce0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/3c2bce05f10f14eb436b5d7c1f0301774f89524e) Thanks [@colll78](https://github.com/colll78)! - Release the latest main branch fixes for provider cost models and the UPLC dependency update. This also bumps lucid so consumers receive the updated internal package versions.

- Updated dependencies [[`3c2bce0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/3c2bce05f10f14eb436b5d7c1f0301774f89524e)]:
  - @lucid-evolution/core-types@0.1.23
  - @lucid-evolution/provider@0.1.92
  - @lucid-evolution/uplc@0.2.21
  - @lucid-evolution/utils@0.1.67
  - @lucid-evolution/plutus@0.1.30
  - @lucid-evolution/sign_data@0.1.26
  - @lucid-evolution/wallet@0.1.73

## 0.4.30

### Patch Changes

- [`479014c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/479014c031a52ab5ba9bc0381b584634fac06e04) Thanks [@colll78](https://github.com/colll78)! - Fix Kupmios Kupo quantity decoding and harden Ogmios response handling.

- Updated dependencies [[`479014c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/479014c031a52ab5ba9bc0381b584634fac06e04)]:
  - @lucid-evolution/provider@0.1.91

## 0.4.29

### Patch Changes

- [#636](https://github.com/Anastasia-Labs/lucid-evolution/pull/636) [`6e8779b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6e8779b75558f0036d9c780a27f208ea057156f0) Thanks [@hadelive](https://github.com/hadelive)! - fix consume utxo with datum hash

## 0.4.28

### Patch Changes

- Updated dependencies [[`35e9a99`](https://github.com/Anastasia-Labs/lucid-evolution/commit/35e9a99550cda2a47b482c325aaa397dcb0e9b0f), [`0afcc62`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0afcc62228428beb3d47b66f63fa9d8becb07f10)]:
  - @lucid-evolution/provider@0.1.90
  - @lucid-evolution/uplc@0.2.20
  - @lucid-evolution/utils@0.1.66
  - @lucid-evolution/wallet@0.1.72

## 0.4.27

### Patch Changes

- [#577](https://github.com/Anastasia-Labs/lucid-evolution/pull/577) [`129c5aa`](https://github.com/Anastasia-Labs/lucid-evolution/commit/129c5aa3e2bcdaa3e03485b8d8f60e928246fa91) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - feat: add credential, keyhash, scripthash effects

## 0.4.26

### Patch Changes

- Updated dependencies [[`dc6ab2e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/dc6ab2e2be80f4774f621a2cc5f7b99e4b4d46de)]:
  - @lucid-evolution/provider@0.1.89

## 0.4.25

### Patch Changes

- [#562](https://github.com/Anastasia-Labs/lucid-evolution/pull/562) [`413bef5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/413bef53b925425adb035658146db3ca60331e31) Thanks [@hadelive](https://github.com/hadelive)! - fix duplicate reference inputs

## 0.4.24

### Patch Changes

- [#538](https://github.com/Anastasia-Labs/lucid-evolution/pull/538) [`9503425`](https://github.com/Anastasia-Labs/lucid-evolution/commit/95034257fb3edda5605a76054fdfc70d51640441) Thanks [@hadelive](https://github.com/hadelive)! - expose drepIDToCredential

- Updated dependencies [[`9503425`](https://github.com/Anastasia-Labs/lucid-evolution/commit/95034257fb3edda5605a76054fdfc70d51640441)]:
  - @lucid-evolution/utils@0.1.65
  - @lucid-evolution/provider@0.1.88
  - @lucid-evolution/wallet@0.1.71

## 0.4.23

### Patch Changes

- [#522](https://github.com/Anastasia-Labs/lucid-evolution/pull/522) [`7c3591c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7c3591cc3136b6a429d4c86224c4d8c4ab86bcc3) Thanks [@hadelive](https://github.com/hadelive)! - fix compose minting transactions

- [#505](https://github.com/Anastasia-Labs/lucid-evolution/pull/505) [`39559d1`](https://github.com/Anastasia-Labs/lucid-evolution/commit/39559d17954a9e5d07d54acad69558a9522397ca) Thanks [@hadelive](https://github.com/hadelive)! - Added Math.ceil to round up floating-point fee calculations before converting to BigInt. This fixes an issue where BigInt was being created from non-integer values, which could lead to runtime errors.

## 0.4.22

### Patch Changes

- [#493](https://github.com/Anastasia-Labs/lucid-evolution/pull/493) [`9ad2c36`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9ad2c366e4647423adc7a81753fd084255358709) Thanks [@hadelive](https://github.com/hadelive)! - drepid to credential

- [#478](https://github.com/Anastasia-Labs/lucid-evolution/pull/478) [`d7bed7f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d7bed7fa15939e852811f5abc7ab928c7c303718) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - improve emulator test structure; update emulator provider; upgrade effect dependency at lucid package

- Updated dependencies [[`d7bed7f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d7bed7fa15939e852811f5abc7ab928c7c303718)]:
  - @lucid-evolution/provider@0.1.87

## 0.4.21

### Patch Changes

- [#485](https://github.com/Anastasia-Labs/lucid-evolution/pull/485) [`2335ef1`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2335ef101f8a5d2a92324c7fd8536d5d8927531e) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - attempt to fix drep issue

- Updated dependencies [[`2335ef1`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2335ef101f8a5d2a92324c7fd8536d5d8927531e), [`09a41ae`](https://github.com/Anastasia-Labs/lucid-evolution/commit/09a41ae8b7030dd3f4e04d6721e1d9fa77e02b12)]:
  - @lucid-evolution/core-types@0.1.22
  - @lucid-evolution/uplc@0.2.19
  - @lucid-evolution/plutus@0.1.29
  - @lucid-evolution/provider@0.1.86
  - @lucid-evolution/sign_data@0.1.25
  - @lucid-evolution/utils@0.1.64
  - @lucid-evolution/wallet@0.1.70

## 0.4.20

### Patch Changes

- [#475](https://github.com/Anastasia-Labs/lucid-evolution/pull/475) [`377add4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/377add4ac84ec8e278485426e92e9dabe1826593) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - Previously, readFrom directly used TxBuilderConfig as input, which contradicted the builder design, where all TxBuilder modules are effect types and depend on TxConfig as Context. This mismatch led to conflicts with the compose API.

  To resolve this, TxConfig is now passed via dependency injection, aligning readFrom with the effect-driven architecture of the TxBuilder modules.

## 0.4.19

### Patch Changes

- [#472](https://github.com/Anastasia-Labs/lucid-evolution/pull/472) [`0342519`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0342519266ca6ff9e96c1e646f7150b78ba095a8) Thanks [@hadelive](https://github.com/hadelive)! - support esd,cjs

- Updated dependencies [[`0342519`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0342519266ca6ff9e96c1e646f7150b78ba095a8)]:
  - @lucid-evolution/utils@0.1.63
  - @lucid-evolution/provider@0.1.85
  - @lucid-evolution/wallet@0.1.69

## 0.4.18

### Patch Changes

- [#459](https://github.com/Anastasia-Labs/lucid-evolution/pull/459) [`59b51f9`](https://github.com/Anastasia-Labs/lucid-evolution/commit/59b51f96f4201d464b91ec44467963789f7b9983) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - UTXO handling to normalize entries containing both a `datum` and `datumHash`.
  The `datum` field is now removed when a `datumHash` is present to ensure consistency and avoid errors during transaction evaluation.
- Updated dependencies [[`59b51f9`](https://github.com/Anastasia-Labs/lucid-evolution/commit/59b51f96f4201d464b91ec44467963789f7b9983)]:
  - @lucid-evolution/utils@0.1.62
  - @lucid-evolution/provider@0.1.84
  - @lucid-evolution/wallet@0.1.68

## 0.4.17

### Patch Changes

- Updated dependencies [[`855cc2a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/855cc2a55f4789571cdfa1adaa25948fa49ece30)]:
  - @lucid-evolution/provider@0.1.83

## 0.4.16

### Patch Changes

- Updated dependencies [[`9e8cfc6`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9e8cfc6c47fb3d6e45f397f944321c2fe5cf610a)]:
  - @lucid-evolution/utils@0.1.61
  - @lucid-evolution/provider@0.1.82
  - @lucid-evolution/wallet@0.1.67

## 0.4.15

### Patch Changes

- [#444](https://github.com/Anastasia-Labs/lucid-evolution/pull/444) [`d6870fb`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d6870fbbd478fae445f33b1841180f7124ac0ce8) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - allow undefined datum output

- [#443](https://github.com/Anastasia-Labs/lucid-evolution/pull/443) [`dd3bd77`](https://github.com/Anastasia-Labs/lucid-evolution/commit/dd3bd772f59fc774c32b140e1e06314df2c69e4b) Thanks [@nikhils9](https://github.com/nikhils9)! - Fix `unixTimeToSlot` for Custom network

- Updated dependencies [[`8622e93`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8622e93a002c4e9bc797d9e2e5d6804f573d1261), [`a375179`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a375179960e0d17a17d97474c53b9f285c9d5ad0), [`dd3bd77`](https://github.com/Anastasia-Labs/lucid-evolution/commit/dd3bd772f59fc774c32b140e1e06314df2c69e4b)]:
  - @lucid-evolution/wallet@0.1.66
  - @lucid-evolution/uplc@0.2.18
  - @lucid-evolution/utils@0.1.60
  - @lucid-evolution/provider@0.1.81

## 0.4.14

### Patch Changes

- [#436](https://github.com/Anastasia-Labs/lucid-evolution/pull/436) [`6844e1e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6844e1ebc5f2bdb2ef7987d67e926cb8f4d8d427) Thanks [@hadelive](https://github.com/hadelive)! - minimum fee used in collateral calc

- Updated dependencies [[`6844e1e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6844e1ebc5f2bdb2ef7987d67e926cb8f4d8d427)]:
  - @lucid-evolution/provider@0.1.80

## 0.4.13

### Patch Changes

- Updated dependencies [[`4e01e51`](https://github.com/Anastasia-Labs/lucid-evolution/commit/4e01e51b2afba34d3ef1d089722a1294c7f253bc)]:
  - @lucid-evolution/provider@0.1.79

## 0.4.12

### Patch Changes

- Updated dependencies [[`87dbc3a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/87dbc3a93c2181ec26f984ac6e5bb73b6e1553c5)]:
  - @lucid-evolution/provider@0.1.78

## 0.4.11

### Patch Changes

- [#427](https://github.com/Anastasia-Labs/lucid-evolution/pull/427) [`3e5b782`](https://github.com/Anastasia-Labs/lucid-evolution/commit/3e5b78248560b7545c0d807de84168b66caed39d) Thanks [@hadelive](https://github.com/hadelive)! - default burnable lovelace

## 0.4.10

### Patch Changes

- [#423](https://github.com/Anastasia-Labs/lucid-evolution/pull/423) [`d51efd2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d51efd29f9b8637b9ec05e4ee8556451727a3442) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - enforce single encoding for tx evaluation in providerrs; fix blockfrost redeemer labels

- Updated dependencies [[`d51efd2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d51efd29f9b8637b9ec05e4ee8556451727a3442)]:
  - @lucid-evolution/provider@0.1.77
  - @lucid-evolution/utils@0.1.59
  - @lucid-evolution/wallet@0.1.65

## 0.4.9

### Patch Changes

- [#420](https://github.com/Anastasia-Labs/lucid-evolution/pull/420) [`f8bf954`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f8bf954959518f3dd96837a619cd96c6d3048944) Thanks [@hadelive](https://github.com/hadelive)! - fix double cbor encoding

- Updated dependencies [[`f8bf954`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f8bf954959518f3dd96837a619cd96c6d3048944)]:
  - @lucid-evolution/provider@0.1.76
  - @lucid-evolution/utils@0.1.58
  - @lucid-evolution/wallet@0.1.64

## 0.4.8

### Patch Changes

- [#418](https://github.com/Anastasia-Labs/lucid-evolution/pull/418) [`45a541f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/45a541ff10fd8ddf21036848c7b67e380e36518f) Thanks [@hadelive](https://github.com/hadelive)! - double cbor encoding

- Updated dependencies [[`45a541f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/45a541ff10fd8ddf21036848c7b67e380e36518f)]:
  - @lucid-evolution/provider@0.1.75
  - @lucid-evolution/utils@0.1.57
  - @lucid-evolution/wallet@0.1.63

## 0.4.7

### Patch Changes

- [#413](https://github.com/Anastasia-Labs/lucid-evolution/pull/413) [`898777b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/898777beac2e10ca176a9c7bc6295a3af1bc8a60) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - Enable the creation of a Lucid instance with undefined providers and networks.

## 0.4.6

### Patch Changes

- [#410](https://github.com/Anastasia-Labs/lucid-evolution/pull/410) [`2ef5e3c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2ef5e3c166799e3d7eeeb642205a33a27ab2c324) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - supports single and double cbor encoding

- Updated dependencies [[`7857343`](https://github.com/Anastasia-Labs/lucid-evolution/commit/785734347e5b4d99a20866f715884f5c7e9a2d0c), [`2ef5e3c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2ef5e3c166799e3d7eeeb642205a33a27ab2c324)]:
  - @lucid-evolution/utils@0.1.56
  - @lucid-evolution/provider@0.1.74
  - @lucid-evolution/wallet@0.1.62

## 0.4.5

### Patch Changes

- [#406](https://github.com/Anastasia-Labs/lucid-evolution/pull/406) [`18c3c4d`](https://github.com/Anastasia-Labs/lucid-evolution/commit/18c3c4d3676fa12d631b177116d93c35896ecea4) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix cbor encoding/decoding in browser, installed cbor-x

- Updated dependencies [[`18c3c4d`](https://github.com/Anastasia-Labs/lucid-evolution/commit/18c3c4d3676fa12d631b177116d93c35896ecea4)]:
  - @lucid-evolution/utils@0.1.55
  - @lucid-evolution/provider@0.1.73
  - @lucid-evolution/wallet@0.1.61

## 0.4.4

### Patch Changes

- [#402](https://github.com/Anastasia-Labs/lucid-evolution/pull/402) [`f304a79`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f304a798fbc0b48e5005867bea103ce4046608d6) Thanks [@hadelive](https://github.com/hadelive)! - cjs compatible

- Updated dependencies [[`f304a79`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f304a798fbc0b48e5005867bea103ce4046608d6)]:
  - @lucid-evolution/provider@0.1.72
  - @lucid-evolution/utils@0.1.54
  - @lucid-evolution/wallet@0.1.60

## 0.4.3

### Patch Changes

- [#397](https://github.com/Anastasia-Labs/lucid-evolution/pull/397) [`0e5e891`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0e5e89143e28957144466863a3518761f2ef71ee) Thanks [@hadelive](https://github.com/hadelive)! - fix compose

## 0.4.2

### Patch Changes

- [#392](https://github.com/Anastasia-Labs/lucid-evolution/pull/392) [`56f2d6f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/56f2d6f47fed754accbdc8988014d12bb1319cce) Thanks [@hadelive](https://github.com/hadelive)! - inlude tiny change in fee

## 0.4.1

### Patch Changes

- [#389](https://github.com/Anastasia-Labs/lucid-evolution/pull/389) [`23f1fdd`](https://github.com/Anastasia-Labs/lucid-evolution/commit/23f1fddf74b131a4f6ee28e8c4d7020bf62d8bcc) Thanks [@sourabhxyz](https://github.com/sourabhxyz)! - add collateral only when Script is not NativeScript

## 0.4.0

### Minor Changes

- [#383](https://github.com/Anastasia-Labs/lucid-evolution/pull/383) [`0baf07f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0baf07fa5c0affadabdc7b8b581d3e4c6260960f) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - Make I/O-bound computations optional by allowing preset protocol parameters during Lucid initialization and preset wallet UTXOs during transaction building. Updated Effect library to the latest version.

### Patch Changes

- Updated dependencies [[`0baf07f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0baf07fa5c0affadabdc7b8b581d3e4c6260960f)]:
  - @lucid-evolution/provider@0.1.71
  - @lucid-evolution/utils@0.1.53
  - @lucid-evolution/wallet@0.1.59

## 0.3.53

### Patch Changes

- Updated dependencies [[`ca75789`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ca75789d60316387b08404d25d6181921e3b9c9a)]:
  - @lucid-evolution/utils@0.1.52
  - @lucid-evolution/provider@0.1.70
  - @lucid-evolution/wallet@0.1.58

## 0.3.52

### Patch Changes

- [#378](https://github.com/Anastasia-Labs/lucid-evolution/pull/378) [`fbb2404`](https://github.com/Anastasia-Labs/lucid-evolution/commit/fbb2404465673d71488a86594640eb5e4246a57d) Thanks [@hadelive](https://github.com/hadelive)! - support map redeemer

- Updated dependencies [[`fbb2404`](https://github.com/Anastasia-Labs/lucid-evolution/commit/fbb2404465673d71488a86594640eb5e4246a57d)]:
  - @lucid-evolution/provider@0.1.69

## 0.3.51

### Patch Changes

- [#373](https://github.com/Anastasia-Labs/lucid-evolution/pull/373) [`bcea535`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bcea535356fa72e6582d02a4c8aea2cd0e614e42) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - expose CML.Transaction; set constitutionalCommitteeMinSize as optional type schema

- Updated dependencies [[`bcea535`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bcea535356fa72e6582d02a4c8aea2cd0e614e42)]:
  - @lucid-evolution/provider@0.1.68

## 0.3.50

### Patch Changes

- Updated dependencies [[`d60c249`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d60c24906fa0133b993185d86d3834a159c79a27)]:
  - @lucid-evolution/provider@0.1.67

## 0.3.49

### Patch Changes

- [#366](https://github.com/Anastasia-Labs/lucid-evolution/pull/366) [`fe6beb0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/fe6beb024053f262b0441ea1777eddee1b90e07d) Thanks [@hadelive](https://github.com/hadelive)! - update process certs

## 0.3.48

### Patch Changes

- [#364](https://github.com/Anastasia-Labs/lucid-evolution/pull/364) [`9b6312d`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9b6312d319c3cd378030fc72e974403becb0257b) Thanks [@hadelive](https://github.com/hadelive)! - update script cert

## 0.3.47

### Patch Changes

- [#359](https://github.com/Anastasia-Labs/lucid-evolution/pull/359) [`cb6476b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/cb6476be9455f9d3fc599cda450c9ec5bbe5a500) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add return .lucidConfig()

## 0.3.46

### Patch Changes

- [#357](https://github.com/Anastasia-Labs/lucid-evolution/pull/357) [`974c5ef`](https://github.com/Anastasia-Labs/lucid-evolution/commit/974c5efb56db592ed4bc3c84ca3b5a4659182a51) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add canonical format option

- Updated dependencies [[`974c5ef`](https://github.com/Anastasia-Labs/lucid-evolution/commit/974c5efb56db592ed4bc3c84ca3b5a4659182a51)]:
  - @lucid-evolution/plutus@0.1.28
  - @lucid-evolution/utils@0.1.51
  - @lucid-evolution/provider@0.1.66
  - @lucid-evolution/wallet@0.1.57

## 0.3.45

### Patch Changes

- Updated dependencies [[`310559c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/310559c2241c3fd4564b33db8f46fd2fc1d5e936)]:
  - @lucid-evolution/uplc@0.2.17
  - @lucid-evolution/utils@0.1.50
  - @lucid-evolution/provider@0.1.65
  - @lucid-evolution/wallet@0.1.56

## 0.3.44

### Patch Changes

- [#348](https://github.com/Anastasia-Labs/lucid-evolution/pull/348) [`7f9c1a4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7f9c1a4e23bdfe934e22865d364651936c183070) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - set collateral option

## 0.3.43

### Patch Changes

- [#346](https://github.com/Anastasia-Labs/lucid-evolution/pull/346) [`d3b97fe`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d3b97fe49d164e62ebd56b80da1767d4fe10a106) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - execute programs when returning config()

## 0.3.42

### Patch Changes

- [#343](https://github.com/Anastasia-Labs/lucid-evolution/pull/343) [`54ef5c2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/54ef5c23b173dd43f9e86089c7a95acb0c7a42eb) Thanks [@hadelive](https://github.com/hadelive)! - support native-script stake

## 0.3.41

### Patch Changes

- Updated dependencies [[`33135ed`](https://github.com/Anastasia-Labs/lucid-evolution/commit/33135ed8532a3140025751cbc7e1b7efae74545d)]:
  - @lucid-evolution/uplc@0.2.16
  - @lucid-evolution/utils@0.1.49
  - @lucid-evolution/provider@0.1.64
  - @lucid-evolution/wallet@0.1.55

## 0.3.40

### Patch Changes

- [#337](https://github.com/Anastasia-Labs/lucid-evolution/pull/337) [`ad4e56f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ad4e56f9556e99b6b534dd476ca5fc38f6fcd3d6) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update aiken uplc to 1.1.3; add redeemer utils; update redeemer types

- Updated dependencies [[`ad4e56f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ad4e56f9556e99b6b534dd476ca5fc38f6fcd3d6)]:
  - @lucid-evolution/core-types@0.1.21
  - @lucid-evolution/provider@0.1.63
  - @lucid-evolution/utils@0.1.48
  - @lucid-evolution/uplc@0.2.15
  - @lucid-evolution/plutus@0.1.27
  - @lucid-evolution/sign_data@0.1.24
  - @lucid-evolution/wallet@0.1.54

## 0.3.39

### Patch Changes

- Updated dependencies [[`2e25677`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2e256779181e0f79ccbf0f1eaaae432795d4315d)]:
  - @lucid-evolution/uplc@0.2.14
  - @lucid-evolution/utils@0.1.47
  - @lucid-evolution/provider@0.1.62
  - @lucid-evolution/wallet@0.1.53

## 0.3.38

### Patch Changes

- [#331](https://github.com/Anastasia-Labs/lucid-evolution/pull/331) [`5f573dd`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5f573dddf53fa711f69cbdff42ede4aea61ffcbc) Thanks [@nikhils9](https://github.com/nikhils9)! - Fix `RedeemerBuilder` issue with `mintAssets`

## 0.3.37

### Patch Changes

- [#330](https://github.com/Anastasia-Labs/lucid-evolution/pull/330) [`876fee9`](https://github.com/Anastasia-Labs/lucid-evolution/commit/876fee988089ec56355a68f0279899c1d299b9cc) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix toOgmiosAssets

- [#333](https://github.com/Anastasia-Labs/lucid-evolution/pull/333) [`d0ae360`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d0ae360e432822796f8db9e985a894f17bf385b9) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add canonical format

- Updated dependencies [[`876fee9`](https://github.com/Anastasia-Labs/lucid-evolution/commit/876fee988089ec56355a68f0279899c1d299b9cc), [`d0ae360`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d0ae360e432822796f8db9e985a894f17bf385b9)]:
  - @lucid-evolution/provider@0.1.61
  - @lucid-evolution/utils@0.1.46
  - @lucid-evolution/wallet@0.1.52

## 0.3.36

### Patch Changes

- Updated dependencies [[`95e9d98`](https://github.com/Anastasia-Labs/lucid-evolution/commit/95e9d983692e15ac114c2b4cf3496f6854d23bed)]:
  - @lucid-evolution/uplc@0.2.13
  - @lucid-evolution/utils@0.1.45
  - @lucid-evolution/provider@0.1.60
  - @lucid-evolution/wallet@0.1.51

## 0.3.35

### Patch Changes

- Updated dependencies [[`a85ae4d`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a85ae4d386287359c734b8342f50a5082ecf1625)]:
  - @lucid-evolution/provider@0.1.59

## 0.3.34

### Patch Changes

- [#323](https://github.com/Anastasia-Labs/lucid-evolution/pull/323) [`a1b58a9`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a1b58a9992c65da63e9ed4f28cbd5a4f31f299be) Thanks [@hadelive](https://github.com/hadelive)! - update committee certs

## 0.3.33

### Patch Changes

- [#321](https://github.com/Anastasia-Labs/lucid-evolution/pull/321) [`5869fe7`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5869fe7e5f99892988f7f372beae004035e31179) Thanks [@hadelive](https://github.com/hadelive)! - fix register drep required wits

- Updated dependencies [[`5869fe7`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5869fe7e5f99892988f7f372beae004035e31179)]:
  - @lucid-evolution/core-types@0.1.20
  - @lucid-evolution/core-utils@0.1.16
  - @lucid-evolution/sign_data@0.1.23
  - @lucid-evolution/provider@0.1.58
  - @lucid-evolution/plutus@0.1.26
  - @lucid-evolution/wallet@0.1.50
  - @lucid-evolution/utils@0.1.44

## 0.3.32

### Patch Changes

- [`0d5831e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0d5831e1aee73f780cee800ff33c25be8da19123) Thanks [@hadelive](https://github.com/hadelive)! - skip reg drep witness

## 0.3.31

### Patch Changes

- Updated dependencies [[`93e4784`](https://github.com/Anastasia-Labs/lucid-evolution/commit/93e4784b3397a13b197b04c4de897c455ae62088)]:
  - @lucid-evolution/core-types@0.1.19
  - @lucid-evolution/plutus@0.1.25
  - @lucid-evolution/provider@0.1.57
  - @lucid-evolution/sign_data@0.1.22
  - @lucid-evolution/utils@0.1.43
  - @lucid-evolution/wallet@0.1.49

## 0.3.30

### Patch Changes

- [#313](https://github.com/Anastasia-Labs/lucid-evolution/pull/313) [`76af78f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/76af78fedb6a41400bb1204596e0ef39953ce82c) Thanks [@hadelive](https://github.com/hadelive)! - Add governance certs

- Updated dependencies [[`76af78f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/76af78fedb6a41400bb1204596e0ef39953ce82c)]:
  - @lucid-evolution/wallet@0.1.48
  - @lucid-evolution/provider@0.1.56

## 0.3.29

### Patch Changes

- [#308](https://github.com/Anastasia-Labs/lucid-evolution/pull/308) [`2afc548`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2afc5485d65c7811a66339daa4c90493026cf51e) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add governance modules

- Updated dependencies [[`2afc548`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2afc5485d65c7811a66339daa4c90493026cf51e)]:
  - @lucid-evolution/core-types@0.1.18
  - @lucid-evolution/provider@0.1.55
  - @lucid-evolution/wallet@0.1.47
  - @lucid-evolution/utils@0.1.42
  - @lucid-evolution/plutus@0.1.24
  - @lucid-evolution/sign_data@0.1.21

## 0.3.28

### Patch Changes

- [#309](https://github.com/Anastasia-Labs/lucid-evolution/pull/309) [`8ddb8c0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8ddb8c0381eb4e0a63715a6abd4aeb77bbd3c162) Thanks [@hadelive](https://github.com/hadelive)! - remove CSL dependency

- Updated dependencies [[`8ddb8c0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8ddb8c0381eb4e0a63715a6abd4aeb77bbd3c162), [`020ba4f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/020ba4fc869a8b41480241ced40ff827e837ab31)]:
  - @lucid-evolution/utils@0.1.41
  - @lucid-evolution/provider@0.1.54
  - @lucid-evolution/wallet@0.1.46

## 0.3.27

### Patch Changes

- [#302](https://github.com/Anastasia-Labs/lucid-evolution/pull/302) [`156c054`](https://github.com/Anastasia-Labs/lucid-evolution/commit/156c0546b15c8ea8d8a8c7c3eb1ba5d78ed60fc1) Thanks [@hadelive](https://github.com/hadelive)! - enable plutusV3

- Updated dependencies [[`156c054`](https://github.com/Anastasia-Labs/lucid-evolution/commit/156c0546b15c8ea8d8a8c7c3eb1ba5d78ed60fc1)]:
  - @lucid-evolution/provider@0.1.53
  - @lucid-evolution/utils@0.1.40
  - @lucid-evolution/uplc@0.2.12
  - @lucid-evolution/wallet@0.1.45

## 0.3.26

### Patch Changes

- [#298](https://github.com/Anastasia-Labs/lucid-evolution/pull/298) [`22a9c9c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/22a9c9ceda21cad992727e3f46ae5dea89a0fe7e) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update datum serialization to cardano_node_format() (indefinite length notation)

- Updated dependencies [[`22a9c9c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/22a9c9ceda21cad992727e3f46ae5dea89a0fe7e), [`083f991`](https://github.com/Anastasia-Labs/lucid-evolution/commit/083f991af49b1dcfe51267bf186db5100136de1d)]:
  - @lucid-evolution/core-types@0.1.17
  - @lucid-evolution/core-utils@0.1.15
  - @lucid-evolution/sign_data@0.1.20
  - @lucid-evolution/provider@0.1.52
  - @lucid-evolution/plutus@0.1.23
  - @lucid-evolution/wallet@0.1.44
  - @lucid-evolution/utils@0.1.39

## 0.3.25

### Patch Changes

- [#278](https://github.com/Anastasia-Labs/lucid-evolution/pull/278) [`538d607`](https://github.com/Anastasia-Labs/lucid-evolution/commit/538d607f63c36b6fe173022b4fe65810d17a1070) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix tx eval regex

## 0.3.24

### Patch Changes

- Updated dependencies [[`9a4f765`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9a4f7656c4f172ce0487a2c7b453a56cb9883921)]:
  - @lucid-evolution/provider@0.1.51

## 0.3.23

### Patch Changes

- Updated dependencies [[`6225208`](https://github.com/Anastasia-Labs/lucid-evolution/commit/62252086fb6d2adbecf56ec94da8b6d7c8a63e08)]:
  - @lucid-evolution/provider@0.1.50

## 0.3.22

### Patch Changes

- [#283](https://github.com/Anastasia-Labs/lucid-evolution/pull/283) [`83cc37c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/83cc37c801f29eaf4d4968f173cbe3e656f7e2a8) Thanks [@nikhils9](https://github.com/nikhils9)! - Export CML

- Updated dependencies [[`8c76538`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8c76538d3d64fc2698d858b1d6c5beaaeb594162)]:
  - @lucid-evolution/provider@0.1.49

## 0.3.21

### Patch Changes

- [#285](https://github.com/Anastasia-Labs/lucid-evolution/pull/285) [`59a15c8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/59a15c83e16c1bf22a44e1e05ff7480ef39cb631) Thanks [@hadelive](https://github.com/hadelive)! - bump cml to 6.0.1-2

- Updated dependencies [[`59a15c8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/59a15c83e16c1bf22a44e1e05ff7480ef39cb631)]:
  - @lucid-evolution/core-types@0.1.16
  - @lucid-evolution/core-utils@0.1.14
  - @lucid-evolution/sign_data@0.1.19
  - @lucid-evolution/provider@0.1.48
  - @lucid-evolution/plutus@0.1.22
  - @lucid-evolution/wallet@0.1.43
  - @lucid-evolution/utils@0.1.38

## 0.3.20

### Patch Changes

- [#279](https://github.com/Anastasia-Labs/lucid-evolution/pull/279) [`018fffc`](https://github.com/Anastasia-Labs/lucid-evolution/commit/018fffc39b97887521cf92296404757ebcfc709b) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - enable mainnet hardfork

## 0.3.19

### Patch Changes

- [#276](https://github.com/Anastasia-Labs/lucid-evolution/pull/276) [`0a87f69`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0a87f692dddc0e080831ac39a7aaa243f0122fbf) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add missing types to selectWallet.fromSeed; export TxSubmit types

- [#272](https://github.com/Anastasia-Labs/lucid-evolution/pull/272) [`56cbe22`](https://github.com/Anastasia-Labs/lucid-evolution/commit/56cbe228b8b1830415a9cb99d4ff66744959b07b) Thanks [@hadelive](https://github.com/hadelive)! - add sign by keyhash

## 0.3.18

### Patch Changes

- [#273](https://github.com/Anastasia-Labs/lucid-evolution/pull/273) [`f119e2f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f119e2f64c3d5869f9a2b44832f267c45a6567e0) Thanks [@hadelive](https://github.com/hadelive)! - fix sellect wallet from private key

- Updated dependencies [[`f119e2f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f119e2f64c3d5869f9a2b44832f267c45a6567e0)]:
  - @lucid-evolution/provider@0.1.47
  - @lucid-evolution/wallet@0.1.42

## 0.3.17

### Patch Changes

- Updated dependencies [[`f8f905a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f8f905aeda20b30a03ba69e4b062a80a7a5be7de)]:
  - @lucid-evolution/core-types@0.1.15
  - @lucid-evolution/provider@0.1.46
  - @lucid-evolution/utils@0.1.37
  - @lucid-evolution/plutus@0.1.21
  - @lucid-evolution/sign_data@0.1.18
  - @lucid-evolution/wallet@0.1.41

## 0.3.16

### Patch Changes

- [#250](https://github.com/Anastasia-Labs/lucid-evolution/pull/250) [`c45c5d2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/c45c5d27f59622a70383871fbc058e817fc94155) Thanks [@nikhils9](https://github.com/nikhils9)! - Fix min ada issue for outputs

## 0.3.15

### Patch Changes

- [#258](https://github.com/Anastasia-Labs/lucid-evolution/pull/258) [`8372b50`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8372b50972bd99d5cfe122ebb0bfb98908484e0d) Thanks [@hadelive](https://github.com/hadelive)! - fix emulator submitTx function

- Updated dependencies [[`8372b50`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8372b50972bd99d5cfe122ebb0bfb98908484e0d)]:
  - @lucid-evolution/core-types@0.1.14
  - @lucid-evolution/provider@0.1.45
  - @lucid-evolution/utils@0.1.36
  - @lucid-evolution/plutus@0.1.20
  - @lucid-evolution/sign_data@0.1.17
  - @lucid-evolution/wallet@0.1.40

## 0.3.14

### Patch Changes

- [#239](https://github.com/Anastasia-Labs/lucid-evolution/pull/239) [`eeab0c2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/eeab0c2bf8b594e47d665f9daa76a3acd5af0acc) Thanks [@nikhils9](https://github.com/nikhils9)! - Enable Conway Era for Preprod

## 0.3.13

### Patch Changes

- [#226](https://github.com/Anastasia-Labs/lucid-evolution/pull/226) [`344b8cb`](https://github.com/Anastasia-Labs/lucid-evolution/commit/344b8cbf376d59fd1b6fbf9a17ab892559bf325f) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix applyParamsToScript; normalize providers test; fix evaluateTx for spent transacions; fix kupmios awaitTx

- Updated dependencies [[`344b8cb`](https://github.com/Anastasia-Labs/lucid-evolution/commit/344b8cbf376d59fd1b6fbf9a17ab892559bf325f)]:
  - @lucid-evolution/provider@0.1.44
  - @lucid-evolution/utils@0.1.35
  - @lucid-evolution/wallet@0.1.39

## 0.3.12

### Patch Changes

- [#243](https://github.com/Anastasia-Labs/lucid-evolution/pull/243) [`4114e3a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/4114e3a21a2d6a0f48e6f7016e3705306e77f11e) Thanks [@hadelive](https://github.com/hadelive)! - add compose tx

## 0.3.11

### Patch Changes

- [#241](https://github.com/Anastasia-Labs/lucid-evolution/pull/241) [`f38f34d`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f38f34d3333cd096fa02f94ebdcbfd344a418240) Thanks [@hadelive](https://github.com/hadelive)! - fix collect ashash-datum utxo

## 0.3.10

### Patch Changes

- [#233](https://github.com/Anastasia-Labs/lucid-evolution/pull/233) [`803086b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/803086be99793f334b8c82eb2edd739b3e57ba37) Thanks [@nikhils9](https://github.com/nikhils9)! - Fix reference script fee issues with coin selection

- [#236](https://github.com/Anastasia-Labs/lucid-evolution/pull/236) [`96aaabd`](https://github.com/Anastasia-Labs/lucid-evolution/commit/96aaabd87142e02f814fce141a5fc9de2a6b5b31) Thanks [@hadelive](https://github.com/hadelive)! - add existing plutus datums witness

- Updated dependencies [[`803086b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/803086be99793f334b8c82eb2edd739b3e57ba37)]:
  - @lucid-evolution/utils@0.1.34
  - @lucid-evolution/provider@0.1.43
  - @lucid-evolution/wallet@0.1.38

## 0.3.9

### Patch Changes

- [#228](https://github.com/Anastasia-Labs/lucid-evolution/pull/228) [`d4b03aa`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d4b03aa121f42d8e27e1062ddf38b09ad9f8a5d9) Thanks [@hadelive](https://github.com/hadelive)! - datum inclusion for asHash kind in payToContract

- [#225](https://github.com/Anastasia-Labs/lucid-evolution/pull/225) [`7c25501`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7c25501e5f11af8d4a1b2e36d3430bf638cb1eed) Thanks [@hadelive](https://github.com/hadelive)! - support conway un_reg cert

- Updated dependencies [[`7c25501`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7c25501e5f11af8d4a1b2e36d3430bf638cb1eed)]:
  - @lucid-evolution/core-utils@0.1.13
  - @lucid-evolution/provider@0.1.42
  - @lucid-evolution/wallet@0.1.37
  - @lucid-evolution/plutus@0.1.19
  - @lucid-evolution/sign_data@0.1.16
  - @lucid-evolution/utils@0.1.33

## 0.3.8

### Patch Changes

- Updated dependencies [[`aec1ccd`](https://github.com/Anastasia-Labs/lucid-evolution/commit/aec1ccd7659e17c07b677f1649977590b830c6bc), [`3fa5522`](https://github.com/Anastasia-Labs/lucid-evolution/commit/3fa55226d7dc182a1515cb034744a3b4343c3c33), [`18dea56`](https://github.com/Anastasia-Labs/lucid-evolution/commit/18dea561759ad569e02af252a89c774e53b74dd7)]:
  - @lucid-evolution/core-types@0.1.13
  - @lucid-evolution/provider@0.1.41
  - @lucid-evolution/wallet@0.1.36
  - @lucid-evolution/core-utils@0.1.12
  - @lucid-evolution/plutus@0.1.18
  - @lucid-evolution/sign_data@0.1.15
  - @lucid-evolution/utils@0.1.32

## 0.3.7

### Patch Changes

- Updated dependencies [[`c96eda2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/c96eda240092a640f0884a8e3071fc5a31b89fcf)]:
  - @lucid-evolution/uplc@0.2.11
  - @lucid-evolution/utils@0.1.31
  - @lucid-evolution/provider@0.1.40
  - @lucid-evolution/wallet@0.1.35

## 0.3.6

### Patch Changes

- Updated dependencies [[`f99d031`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f99d031bd6ccbeffddd01e3ebf869a04978ba4e6)]:
  - @lucid-evolution/core-utils@0.1.11
  - @lucid-evolution/plutus@0.1.17
  - @lucid-evolution/provider@0.1.39
  - @lucid-evolution/sign_data@0.1.14
  - @lucid-evolution/utils@0.1.30
  - @lucid-evolution/wallet@0.1.34

## 0.3.5

### Patch Changes

- [#208](https://github.com/Anastasia-Labs/lucid-evolution/pull/208) [`10d9f80`](https://github.com/Anastasia-Labs/lucid-evolution/commit/10d9f80695928675061fc15b9b18b1c93fb9bb4f) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - deprecate @lucid-evolution/bip39, use bip39 package instead (browser/node compatible)

- Updated dependencies [[`10d9f80`](https://github.com/Anastasia-Labs/lucid-evolution/commit/10d9f80695928675061fc15b9b18b1c93fb9bb4f), [`bf2341f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bf2341f5a5d541fe2ca468fa512e009ab32a1346), [`dc8dc0c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/dc8dc0c76cf2f9666f7e4c6a2452911f4ea6b007)]:
  - @lucid-evolution/wallet@0.1.33
  - @lucid-evolution/utils@0.1.29
  - @lucid-evolution/core-utils@0.1.10
  - @lucid-evolution/uplc@0.2.10
  - @lucid-evolution/provider@0.1.38
  - @lucid-evolution/plutus@0.1.16
  - @lucid-evolution/sign_data@0.1.13

## 0.3.4

### Patch Changes

- [#200](https://github.com/Anastasia-Labs/lucid-evolution/pull/200) [`b4d379c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/b4d379c3429c85468c5137b0d828da0b16fe331f) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix toCBOR now return the transaction instead of tx body, fix wallet from address, cleanup tests

- Updated dependencies [[`b4d379c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/b4d379c3429c85468c5137b0d828da0b16fe331f)]:
  - @lucid-evolution/wallet@0.1.32
  - @lucid-evolution/provider@0.1.37

## 0.3.3

### Patch Changes

- [#195](https://github.com/Anastasia-Labs/lucid-evolution/pull/195) [`e281b5b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e281b5bfe5da9a02e3cda35668c3a3eb18f20092) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add refscript fee to preview

- Updated dependencies [[`e281b5b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e281b5bfe5da9a02e3cda35668c3a3eb18f20092)]:
  - @lucid-evolution/core-types@0.1.12
  - @lucid-evolution/core-utils@0.1.9
  - @lucid-evolution/sign_data@0.1.12
  - @lucid-evolution/provider@0.1.36
  - @lucid-evolution/plutus@0.1.15
  - @lucid-evolution/wallet@0.1.31
  - @lucid-evolution/utils@0.1.28
  - @lucid-evolution/bip39@0.2.11

## 0.3.2

### Patch Changes

- [#155](https://github.com/Anastasia-Labs/lucid-evolution/pull/155) [`5933bce`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5933bced0cc75cb4330439d8a4f8f46ae7a04a50) Thanks [@hadelive](https://github.com/hadelive)! - Add emulator provider

- Updated dependencies [[`5933bce`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5933bced0cc75cb4330439d8a4f8f46ae7a04a50)]:
  - @lucid-evolution/provider@0.1.35
  - @lucid-evolution/wallet@0.1.30

## 0.3.1

### Patch Changes

- [#185](https://github.com/Anastasia-Labs/lucid-evolution/pull/185) [`f0bf16d`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f0bf16db7d043696e31eb1196fc9cf2076fb7ae2) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add assemble tx ; partial sign; toJSON; toCBOR; toHash

- [#183](https://github.com/Anastasia-Labs/lucid-evolution/pull/183) [`8ab1875`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8ab187531e496bd764651328088e99fc09304ca3) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - cleanup tsconfig.json files, use base.json from typescript-config package as extends property

- Updated dependencies [[`8ab1875`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8ab187531e496bd764651328088e99fc09304ca3)]:
  - @lucid-evolution/core-types@0.1.11
  - @lucid-evolution/core-utils@0.1.8
  - @lucid-evolution/sign_data@0.1.11
  - @lucid-evolution/provider@0.1.34
  - @lucid-evolution/plutus@0.1.14
  - @lucid-evolution/wallet@0.1.29
  - @lucid-evolution/bip39@0.2.10
  - @lucid-evolution/utils@0.1.27
  - @lucid-evolution/uplc@0.2.9

## 0.3.0

### Minor Changes

- [#169](https://github.com/Anastasia-Labs/lucid-evolution/pull/169) [`6282481`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6282481a2183cfa1a3deec025552d7432cb35869) Thanks [@nikhils9](https://github.com/nikhils9)! - Auto populate input indices

### Patch Changes

- Updated dependencies [[`6282481`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6282481a2183cfa1a3deec025552d7432cb35869)]:
  - @lucid-evolution/core-types@0.1.10
  - @lucid-evolution/utils@0.1.26
  - @lucid-evolution/plutus@0.1.13
  - @lucid-evolution/provider@0.1.33
  - @lucid-evolution/sign_data@0.1.10
  - @lucid-evolution/wallet@0.1.28

## 0.2.49

### Patch Changes

- Updated dependencies [[`fcd0de0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/fcd0de09e037e5dc92676b219a0ca0c0ae83fd00), [`def34e8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/def34e800af761abcd7b85ba4c6b7c65219d1891)]:
  - @lucid-evolution/wallet@0.1.27
  - @lucid-evolution/bip39@0.2.9
  - @lucid-evolution/utils@0.1.25
  - @lucid-evolution/provider@0.1.32

## 0.2.48

### Patch Changes

- [#174](https://github.com/Anastasia-Labs/lucid-evolution/pull/174) [`f86b74a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f86b74a7a5489012e717b1247771b527f21be424) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - refactor error messages and constructor

- [#174](https://github.com/Anastasia-Labs/lucid-evolution/pull/174) [`e05e805`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e05e8057f2561040fe733bcb895c567ff7d2f0d5) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - improve RunTimeError, refactor TxSubmitError

- Updated dependencies [[`61613f5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/61613f5178045bfe6ba53f1cd4c7b8900431013b), [`f794a5b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f794a5bbec7d1ae39135495827ccca91e9ac9da6), [`f86b74a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f86b74a7a5489012e717b1247771b527f21be424)]:
  - @lucid-evolution/wallet@0.1.26
  - @lucid-evolution/utils@0.1.24
  - @lucid-evolution/provider@0.1.31

## 0.2.47

### Patch Changes

- [#168](https://github.com/Anastasia-Labs/lucid-evolution/pull/168) [`26dc344`](https://github.com/Anastasia-Labs/lucid-evolution/commit/26dc34466e74a8af6b6952dcd705d6f67f9660d0) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - Changes

  - Add kupos and ogmios schemas
  - Support jsonrpc v2
  - Effectful http request
  - Remove websocket from ogmios, use http post instead.
  - Support for ogmios v6
  - Support for kupo 2.8.0

- Updated dependencies [[`26dc344`](https://github.com/Anastasia-Labs/lucid-evolution/commit/26dc34466e74a8af6b6952dcd705d6f67f9660d0)]:
  - @lucid-evolution/provider@0.1.30
  - @lucid-evolution/uplc@0.2.8
  - @lucid-evolution/utils@0.1.23
  - @lucid-evolution/wallet@0.1.25

## 0.2.46

### Patch Changes

- [#164](https://github.com/Anastasia-Labs/lucid-evolution/pull/164) [`7a8956f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7a8956f95a4ae08e520a8a5f0b0ea4a3eabe869a) Thanks [@itsmestale](https://github.com/itsmestale)! - -

  - remove nativeFromJson and nativeJSFromJSon, use scriptFromNative instead
  - add scriptFromCMLNative for CML Native type
  - add parseCMLNative
  - remove native.ts from lucid package
  - reallocate native.test.ts file to utils package

- [#165](https://github.com/Anastasia-Labs/lucid-evolution/pull/165) [`193dd6e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/193dd6ec5f9f8b75bec3fa1318779b6822f34112) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - apply applyDoubleCborEncoding to attached scripts

- Updated dependencies [[`7a8956f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7a8956f95a4ae08e520a8a5f0b0ea4a3eabe869a)]:
  - @lucid-evolution/core-types@0.1.9
  - @lucid-evolution/utils@0.1.22
  - @lucid-evolution/plutus@0.1.12
  - @lucid-evolution/provider@0.1.29
  - @lucid-evolution/sign_data@0.1.9
  - @lucid-evolution/wallet@0.1.24

## 0.2.45

### Patch Changes

- Updated dependencies [[`e63c233`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e63c2334a86a50c3ff9e95a142a9299ed76059a3)]:
  - @lucid-evolution/utils@0.1.21
  - @lucid-evolution/provider@0.1.28
  - @lucid-evolution/wallet@0.1.23

## 0.2.44

### Patch Changes

- [#156](https://github.com/Anastasia-Labs/lucid-evolution/pull/156) [`8b65e91`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8b65e91d8b2f18d0b2e3a9914b424fbc22b96cbc) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - increase fee estimation

## 0.2.43

### Patch Changes

- [#153](https://github.com/Anastasia-Labs/lucid-evolution/pull/153) [`050bfdc`](https://github.com/Anastasia-Labs/lucid-evolution/commit/050bfdc3a85a04c1cc338faa419aa4ac39b1cf49) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - Ensure change address receives minimum required ADA

- [#144](https://github.com/Anastasia-Labs/lucid-evolution/pull/144) [`ed554c4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ed554c45ed4664568af31a6c1cecb2eb5464cab5) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add metadata endpoint

- Updated dependencies [[`ed554c4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ed554c45ed4664568af31a6c1cecb2eb5464cab5)]:
  - @lucid-evolution/core-types@0.1.8
  - @lucid-evolution/core-utils@0.1.7
  - @lucid-evolution/sign_data@0.1.8
  - @lucid-evolution/provider@0.1.27
  - @lucid-evolution/plutus@0.1.11
  - @lucid-evolution/wallet@0.1.22
  - @lucid-evolution/utils@0.1.20
  - @lucid-evolution/bip39@0.2.8
  - @lucid-evolution/uplc@0.2.7

## 0.2.42

### Patch Changes

- [#151](https://github.com/Anastasia-Labs/lucid-evolution/pull/151) [`5760851`](https://github.com/Anastasia-Labs/lucid-evolution/commit/57608517cd86e8e72b577fc34f5ae0d3d37f9a74) Thanks [@nikhils9](https://github.com/nikhils9)! - Fixes to support UTF-8 incompatible asset names

- Updated dependencies [[`5760851`](https://github.com/Anastasia-Labs/lucid-evolution/commit/57608517cd86e8e72b577fc34f5ae0d3d37f9a74)]:
  - @lucid-evolution/utils@0.1.19
  - @lucid-evolution/provider@0.1.26
  - @lucid-evolution/wallet@0.1.21

## 0.2.41

### Patch Changes

- [#145](https://github.com/Anastasia-Labs/lucid-evolution/pull/145) [`df9a386`](https://github.com/Anastasia-Labs/lucid-evolution/commit/df9a3868b7091dc0f3636f0f1561b61e1ec1468b) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix recording of config.totalOutputAssets , pay module was not recording lovelace asset

## 0.2.40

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
  - @lucid-evolution/provider@0.1.25
  - @lucid-evolution/wallet@0.1.20
  - @lucid-evolution/uplc@0.2.6
  - @lucid-evolution/plutus@0.1.10
  - @lucid-evolution/sign_data@0.1.7
  - @lucid-evolution/utils@0.1.18

## 0.2.39

### Patch Changes

- [#136](https://github.com/Anastasia-Labs/lucid-evolution/pull/136) [`c35f159`](https://github.com/Anastasia-Labs/lucid-evolution/commit/c35f159e0446b53fb6f91494b4c0da6587dcf32b) Thanks [@nikhils9](https://github.com/nikhils9)! - Coin selection fixes and few updates

- Updated dependencies [[`c35f159`](https://github.com/Anastasia-Labs/lucid-evolution/commit/c35f159e0446b53fb6f91494b4c0da6587dcf32b)]:
  - @lucid-evolution/provider@0.1.24
  - @lucid-evolution/wallet@0.1.19
  - @lucid-evolution/utils@0.1.17

## 0.2.38

### Patch Changes

- [#137](https://github.com/Anastasia-Labs/lucid-evolution/pull/137) [`aeb4bba`](https://github.com/Anastasia-Labs/lucid-evolution/commit/aeb4bba266fdeab1e47d3911413f30e749bfe564) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add collateral coin selection

- Updated dependencies [[`aeb4bba`](https://github.com/Anastasia-Labs/lucid-evolution/commit/aeb4bba266fdeab1e47d3911413f30e749bfe564)]:
  - @lucid-evolution/utils@0.1.16
  - @lucid-evolution/provider@0.1.23
  - @lucid-evolution/wallet@0.1.18

## 0.2.37

### Patch Changes

- [#134](https://github.com/Anastasia-Labs/lucid-evolution/pull/134) [`e1d5aca`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e1d5aca2c92d6da0bc5bb11776eec7677a56d03a) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix koios schema, improve code structure

- Updated dependencies [[`e1d5aca`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e1d5aca2c92d6da0bc5bb11776eec7677a56d03a)]:
  - @lucid-evolution/provider@0.1.22

## 0.2.36

### Patch Changes

- [#131](https://github.com/Anastasia-Labs/lucid-evolution/pull/131) [`ac31f57`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ac31f579721b1b26b01ad863e03f90032fc2cb6a) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add selectWallet.fromAddress

- Updated dependencies [[`47ca9e2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/47ca9e2227d33b572a011917a3178c8b520a8f98), [`ac31f57`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ac31f579721b1b26b01ad863e03f90032fc2cb6a)]:
  - @lucid-evolution/provider@0.1.21
  - @lucid-evolution/wallet@0.1.17

## 0.2.35

### Patch Changes

- [#128](https://github.com/Anastasia-Labs/lucid-evolution/pull/128) [`1e73c40`](https://github.com/Anastasia-Labs/lucid-evolution/commit/1e73c4098eb0b38f597c9b772f1470333e9dc011) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add Koios provider

- Updated dependencies [[`1e73c40`](https://github.com/Anastasia-Labs/lucid-evolution/commit/1e73c4098eb0b38f597c9b772f1470333e9dc011)]:
  - @lucid-evolution/provider@0.1.20
  - @lucid-evolution/wallet@0.1.16

## 0.2.34

### Patch Changes

- [#126](https://github.com/Anastasia-Labs/lucid-evolution/pull/126) [`11eb043`](https://github.com/Anastasia-Labs/lucid-evolution/commit/11eb043bb7ecf2b0913c6edc1642c7b50808cab5) Thanks [@nikhils9](https://github.com/nikhils9)! - Fix assetsToValue to support non UTF-8 Asset Names

- Updated dependencies [[`11eb043`](https://github.com/Anastasia-Labs/lucid-evolution/commit/11eb043bb7ecf2b0913c6edc1642c7b50808cab5)]:
  - @lucid-evolution/utils@0.1.15
  - @lucid-evolution/provider@0.1.19
  - @lucid-evolution/wallet@0.1.15

## 0.2.33

### Patch Changes

- Updated dependencies [[`25b0416`](https://github.com/Anastasia-Labs/lucid-evolution/commit/25b0416e597edb44bf160c1d3086041b7b4117ff)]:
  - @lucid-evolution/utils@0.1.14
  - @lucid-evolution/provider@0.1.18
  - @lucid-evolution/wallet@0.1.14

## 0.2.32

### Patch Changes

- [#121](https://github.com/Anastasia-Labs/lucid-evolution/pull/121) [`0973c38`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0973c381b00b83679110848cebef7f47a45c5c5b) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - improve code structure

- [#121](https://github.com/Anastasia-Labs/lucid-evolution/pull/121) [`0069b6b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0069b6be467f86c480b39e30ccd14722a66055e6) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - refactor tx signer

- [#121](https://github.com/Anastasia-Labs/lucid-evolution/pull/121) [`57b281f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/57b281f4cf0fd17b3f2ce5326bad2168659d8f5c) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - implement CompleteOptions

- [#121](https://github.com/Anastasia-Labs/lucid-evolution/pull/121) [`a84ac5f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a84ac5f8dcaf699fa5e19ec55b9716a881d649bd) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - selecting utxos can be done to ordered/unordered list

- Updated dependencies [[`a84ac5f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a84ac5f8dcaf699fa5e19ec55b9716a881d649bd)]:
  - @lucid-evolution/utils@0.1.13
  - @lucid-evolution/provider@0.1.17
  - @lucid-evolution/wallet@0.1.13

## 0.2.31

### Patch Changes

- [#119](https://github.com/Anastasia-Labs/lucid-evolution/pull/119) [`d0446f2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d0446f2e2ce9d91e6e514cba97c9ba101c83b66b) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add coin selection algorithm, input selection is done in descending order

- Updated dependencies [[`d0446f2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d0446f2e2ce9d91e6e514cba97c9ba101c83b66b)]:
  - @lucid-evolution/utils@0.1.12
  - @lucid-evolution/provider@0.1.16
  - @lucid-evolution/wallet@0.1.12

## 0.2.30

### Patch Changes

- [#117](https://github.com/Anastasia-Labs/lucid-evolution/pull/117) [`a5cfe27`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a5cfe27dce663f84d07cd0e18ff7f011612e0d59) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add applyParamsToScript; add contract specs using aiken

- Updated dependencies [[`a5cfe27`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a5cfe27dce663f84d07cd0e18ff7f011612e0d59)]:
  - @lucid-evolution/utils@0.1.11
  - @lucid-evolution/provider@0.1.15
  - @lucid-evolution/wallet@0.1.11

## 0.2.29

### Patch Changes

- [#114](https://github.com/Anastasia-Labs/lucid-evolution/pull/114) [`5c6afe7`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5c6afe70f514727a58cc45799500e0c4666c2f62) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix readFrom

- [#116](https://github.com/Anastasia-Labs/lucid-evolution/pull/116) [`ffedcfe`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ffedcfe03e5b88271ed056f8ecdf75e64f8ed1f6) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - enable completeSafe()

## 0.2.28

### Patch Changes

- [#112](https://github.com/Anastasia-Labs/lucid-evolution/pull/112) [`f5e1aa4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f5e1aa43b00e6969b5a4ea23a07c4743c17e074e) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - bring back `complete` endpoint

## 0.2.27

### Patch Changes

- [#110](https://github.com/Anastasia-Labs/lucid-evolution/pull/110) [`d3268d5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d3268d5886cae2c5619ed409ec53458b1fbd426f) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - improve pay module when dealing with Assets

- Updated dependencies [[`d3268d5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d3268d5886cae2c5619ed409ec53458b1fbd426f)]:
  - @lucid-evolution/utils@0.1.10
  - @lucid-evolution/provider@0.1.14
  - @lucid-evolution/wallet@0.1.10

## 0.2.26

### Patch Changes

- Updated dependencies [[`042a0c0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/042a0c0fa1cbea24b3410b2bd319d6e54cfb449f)]:
  - @lucid-evolution/provider@0.1.13

## 0.2.25

### Patch Changes

- [#107](https://github.com/Anastasia-Labs/lucid-evolution/pull/107) [`e883791`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e883791d6262cce816f6831a725391f2c922c934) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - The readFrom module now works with reference scripts. This module now attaches the script from the UTXO.

## 0.2.24

### Patch Changes

- Updated dependencies [[`3a8121c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/3a8121cdd768970a68447019701520c2b2ab2b1e)]:
  - @lucid-evolution/uplc@0.2.5

## 0.2.23

### Patch Changes

- Updated dependencies [[`4aa0a2f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/4aa0a2f87c35998348c5313ebb562ff262365653)]:
  - @lucid-evolution/uplc@0.2.4

## 0.2.22

### Patch Changes

- Updated dependencies [[`1f4f989`](https://github.com/Anastasia-Labs/lucid-evolution/commit/1f4f9896b0d27520ea8892b2e9925bd7b0311425)]:
  - @lucid-evolution/provider@0.1.12

## 0.2.21

### Patch Changes

- Updated dependencies [[`9066018`](https://github.com/Anastasia-Labs/lucid-evolution/commit/90660185c2ce1ddd30b63c2e126e8e689b419deb)]:
  - @lucid-evolution/uplc@0.2.4

## 0.2.20

### Patch Changes

- Updated dependencies [[`53e5c64`](https://github.com/Anastasia-Labs/lucid-evolution/commit/53e5c64ce67a8345d949bdad93065b5750615c36)]:
  - @lucid-evolution/uplc@0.2.3

## 0.2.19

### Patch Changes

- [#91](https://github.com/Anastasia-Labs/lucid-evolution/pull/91) [`05a492f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/05a492ff90199758088bcc6536cc62f5f85040a8) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add browser support

- Updated dependencies [[`05a492f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/05a492ff90199758088bcc6536cc62f5f85040a8)]:
  - @lucid-evolution/core-types@0.1.6
  - @lucid-evolution/core-utils@0.1.6
  - @lucid-evolution/sign_data@0.1.6
  - @lucid-evolution/provider@0.1.11
  - @lucid-evolution/plutus@0.1.9
  - @lucid-evolution/wallet@0.1.9
  - @lucid-evolution/bip39@0.2.7
  - @lucid-evolution/utils@0.1.9

## 0.2.18

### Patch Changes

- Updated dependencies [[`4c8c0d4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/4c8c0d406d66770b1c6104f590b92cf0849b5ad5)]:
  - @lucid-evolution/uplc@0.2.2

## 0.2.17

### Patch Changes

- [#86](https://github.com/Anastasia-Labs/lucid-evolution/pull/86) [`6eacab5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6eacab5c108485877879a2deffd2f8a1369ac172) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - - fix: use TransactionOutputBuilder.() instead of TransactionOutput.new()

  - test: enable all preprod tests
  - test: update test
  - refactor: code structure
  - test: add hello contract test using retry implementation

- [#86](https://github.com/Anastasia-Labs/lucid-evolution/pull/86) [`23220d3`](https://github.com/Anastasia-Labs/lucid-evolution/commit/23220d3da741d0e413dc89d8380129bee5fa79f6) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - refactor code

- Updated dependencies [[`6eacab5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6eacab5c108485877879a2deffd2f8a1369ac172), [`9799ffd`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9799ffd90bbbf393bcf91c95733a1486367650e2), [`a8abb5d`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a8abb5df4b6d233e314a36f0948c95ab15f784bb)]:
  - @lucid-evolution/provider@0.1.10
  - @lucid-evolution/wallet@0.1.8
  - @lucid-evolution/utils@0.1.8

## 0.2.16

### Patch Changes

- [#84](https://github.com/Anastasia-Labs/lucid-evolution/pull/84) [`2fb5635`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2fb56356fbdfc41c5dc7328456559c8aaf8dbf15) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - - refactor: fetch wallet utxos only once
  - refactor: change code structure
  - refactor: move CML to core file
  - refactor: set core file for CML lib
  - build(upgrade): bump packages version
- Updated dependencies [[`2fb5635`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2fb56356fbdfc41c5dc7328456559c8aaf8dbf15)]:
  - @lucid-evolution/core-types@0.1.5
  - @lucid-evolution/core-utils@0.1.5
  - @lucid-evolution/sign_data@0.1.5
  - @lucid-evolution/provider@0.1.9
  - @lucid-evolution/plutus@0.1.8
  - @lucid-evolution/wallet@0.1.7
  - @lucid-evolution/bip39@0.2.6
  - @lucid-evolution/utils@0.1.7

## 0.2.15

### Patch Changes

- Updated dependencies [[`30cec9b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/30cec9b9f07ef8fbe478d67ef8d42b2aa841efb3)]:
  - @lucid-evolution/provider@0.1.8

## 0.2.14

### Patch Changes

- [`5cd6e9c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5cd6e9c673789499585c321e3d7569bbfae8b8e9) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - - fix: interval now returns effect, payToContract yield the effect
  - feat: add pool module
  - refactor: cleanup use new syntax
  - fix: payToContract checks for empty datum
  - refactor: rename addressFromWithNetworkCheck to toCMLAddress, and reuse validateAddressDetails
  - refactor: cleanup stake module
  - fix: export Errors
  - fix: add proper tag name to TxSignerError

## 0.2.13

### Patch Changes

- Updated dependencies [[`73f7090`](https://github.com/Anastasia-Labs/lucid-evolution/commit/73f7090bf7571f595ce202d11552b62dac0c3028)]:
  - @lucid-evolution/provider@0.1.7

## 0.2.12

### Patch Changes

- Updated dependencies [[`ed27a6f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ed27a6fe707767dfc9332e242a8af939fc286db2)]:
  - @lucid-evolution/provider@0.1.6
  - @lucid-evolution/utils@0.1.6
  - @lucid-evolution/wallet@0.1.6

## 0.2.11

### Patch Changes

- [#74](https://github.com/Anastasia-Labs/lucid-evolution/pull/74) [`c97d83d`](https://github.com/Anastasia-Labs/lucid-evolution/commit/c97d83de7c43477aeb3a0cc2ef5de71697a1262c) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - bump lucid

## 0.2.9

### Patch Changes

- [#72](https://github.com/Anastasia-Labs/lucid-evolution/pull/72) [`459df3e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/459df3e95fd55ccdf48fc9cd63e850c053d2f470) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - bump all packages

- Updated dependencies [[`459df3e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/459df3e95fd55ccdf48fc9cd63e850c053d2f470)]:
  - @lucid-evolution/bip39@0.2.5
  - @lucid-evolution/core-types@0.1.4
  - @lucid-evolution/core-utils@0.1.4
  - @lucid-evolution/plutus@0.1.7
  - @lucid-evolution/provider@0.1.5
  - @lucid-evolution/sign_data@0.1.4
  - @lucid-evolution/uplc@0.2.1
  - @lucid-evolution/utils@0.1.5
  - @lucid-evolution/wallet@0.1.5

## 0.2.8

### Patch Changes

- [#51](https://github.com/Anastasia-Labs/lucid-evolution/pull/51) [`bcda3fc`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bcda3fc3ca9dc13e93ef95929af2fe6fd0937e60) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - Introduced a new function, applyDoubleCborEncoding, which offers double bytestring encoding capability to scripts.
  Notably, this function was previously dependent on `lucid-cardano`, but now our package is completely detached from it.

- [#54](https://github.com/Anastasia-Labs/lucid-evolution/pull/54) [`327bed5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/327bed54586d65675003bfcfb15f364aee4dec14) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update transaction builder utils

- [#65](https://github.com/Anastasia-Labs/lucid-evolution/pull/65) [`4e86d3b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/4e86d3b43398654dc67e6bcafe13502908511870) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - refactor to use one async call when fetching protocol parameters

- [#53](https://github.com/Anastasia-Labs/lucid-evolution/pull/53) [`bedcbd0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bedcbd0d5405b05a651ef228dce5aaf24ead96ae) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - improve errors

- [#63](https://github.com/Anastasia-Labs/lucid-evolution/pull/63) [`70a5b80`](https://github.com/Anastasia-Labs/lucid-evolution/commit/70a5b809903f1e0dbef96ff6e5d32d8507ed442d) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add stake modules

- [#71](https://github.com/Anastasia-Labs/lucid-evolution/pull/71) [`aa1aab8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/aa1aab867b4c6335f1307264d448dcdcddaa7906) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add withdraw module

- [#67](https://github.com/Anastasia-Labs/lucid-evolution/pull/67) [`8522fa7`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8522fa7a09cdec0cdd240fd76230b3dd0ce1b2a6) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix missing certificate builder for Plutus V1 and V2

- [#54](https://github.com/Anastasia-Labs/lucid-evolution/pull/54) [`4c6470b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/4c6470bc9f7387f7a5060ce6b6d4c595ed18af37) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update error structure

- Updated dependencies [[`bcda3fc`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bcda3fc3ca9dc13e93ef95929af2fe6fd0937e60), [`70a5b80`](https://github.com/Anastasia-Labs/lucid-evolution/commit/70a5b809903f1e0dbef96ff6e5d32d8507ed442d), [`70a5b80`](https://github.com/Anastasia-Labs/lucid-evolution/commit/70a5b809903f1e0dbef96ff6e5d32d8507ed442d), [`aa1aab8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/aa1aab867b4c6335f1307264d448dcdcddaa7906), [`8522fa7`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8522fa7a09cdec0cdd240fd76230b3dd0ce1b2a6)]:
  - @lucid-evolution/utils@0.1.4
  - @lucid-evolution/wallet@0.1.4
  - @lucid-evolution/bip39@0.2.4
  - @lucid-evolution/provider@0.1.4

## 0.2.7

### Patch Changes

- [#49](https://github.com/Anastasia-Labs/lucid-evolution/pull/49) [`484a3c6`](https://github.com/Anastasia-Labs/lucid-evolution/commit/484a3c6bf273cedc0aa914eccebb4d78d633bdf4) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - - bump CMl version 5.2
  - remove toCMLTransactionHash , use CML.hash_transaction which is the fixed function from CML 5.2
- Updated dependencies [[`484a3c6`](https://github.com/Anastasia-Labs/lucid-evolution/commit/484a3c6bf273cedc0aa914eccebb4d78d633bdf4)]:
  - @lucid-evolution/core-types@0.1.3
  - @lucid-evolution/core-utils@0.1.3
  - @lucid-evolution/sign_data@0.1.3
  - @lucid-evolution/provider@0.1.3
  - @lucid-evolution/plutus@0.1.6
  - @lucid-evolution/wallet@0.1.3
  - @lucid-evolution/bip39@0.2.3
  - @lucid-evolution/utils@0.1.3

## 0.2.6

### Patch Changes

- Updated dependencies [[`67b178b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/67b178be520f53fe6901cac2c8573170408f861a)]:
  - @lucid-evolution/core-types@0.1.2
  - @lucid-evolution/core-utils@0.1.2
  - @lucid-evolution/sign_data@0.1.2
  - @lucid-evolution/provider@0.1.2
  - @lucid-evolution/plutus@0.1.5
  - @lucid-evolution/wallet@0.1.2
  - @lucid-evolution/bip39@0.2.2
  - @lucid-evolution/utils@0.1.2

## 0.2.5

### Patch Changes

- [#45](https://github.com/Anastasia-Labs/lucid-evolution/pull/45) [`0f2e140`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0f2e1404e4a476b5003f2937c01943ffd536fbd4) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add dual export

- Updated dependencies [[`0f2e140`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0f2e1404e4a476b5003f2937c01943ffd536fbd4)]:
  - @lucid-evolution/core-types@0.1.1
  - @lucid-evolution/core-utils@0.1.1
  - @lucid-evolution/sign_data@0.1.1
  - @lucid-evolution/provider@0.1.1
  - @lucid-evolution/plutus@0.1.4
  - @lucid-evolution/wallet@0.1.1
  - @lucid-evolution/bip39@0.2.1
  - @lucid-evolution/utils@0.1.1

## 0.2.4

### Patch Changes

- [#43](https://github.com/Anastasia-Labs/lucid-evolution/pull/43) [`5c1b342`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5c1b3420e5eab81fea7500671587e5a19bb083d9) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - improve typebox import

- Updated dependencies [[`5c1b342`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5c1b3420e5eab81fea7500671587e5a19bb083d9)]:
  - @lucid-evolution/plutus@0.1.3
  - @lucid-evolution/utils@0.1.0

## 0.2.3

### Patch Changes

- Updated dependencies [[`6b90b68`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6b90b682cc86a14c09b62a7f21b304ad2b741d6c)]:
  - @lucid-evolution/plutus@0.1.2
  - @lucid-evolution/utils@0.1.0

## 0.2.2

### Patch Changes

- [#39](https://github.com/Anastasia-Labs/lucid-evolution/pull/39) [`fd57517`](https://github.com/Anastasia-Labs/lucid-evolution/commit/fd57517a5baac5fcd8c4bd86bd06b5a03311a890) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add proper dependencies

- Updated dependencies [[`fd57517`](https://github.com/Anastasia-Labs/lucid-evolution/commit/fd57517a5baac5fcd8c4bd86bd06b5a03311a890)]:
  - @lucid-evolution/plutus@0.1.1
  - @lucid-evolution/utils@0.1.0

## 0.2.1

### Patch Changes

- [#37](https://github.com/Anastasia-Labs/lucid-evolution/pull/37) [`958725c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/958725ce9e8854503f6d88b686d02ffb2506b0ae) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add lucid-cardano as temp dependency

## 0.2.0

### Minor Changes

- [#36](https://github.com/Anastasia-Labs/lucid-evolution/pull/36) [`fea08c4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/fea08c44cdc52e58ed7a20ab4dc2566e708e8a21) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix building

### Patch Changes

- [#34](https://github.com/Anastasia-Labs/lucid-evolution/pull/34) [`eec471b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/eec471b6b577bb194a93015a54abca88803e08b5) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update package.json info

- Updated dependencies [[`fea08c4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/fea08c44cdc52e58ed7a20ab4dc2566e708e8a21)]:
  - @lucid-evolution/bip39@0.2.0
  - @lucid-evolution/core-types@0.1.0
  - @lucid-evolution/core-utils@0.1.0
  - @lucid-evolution/plutus@0.1.0
  - @lucid-evolution/provider@0.1.0
  - @lucid-evolution/sign_data@0.1.0
  - @lucid-evolution/uplc@0.2.0
  - @lucid-evolution/utils@0.1.0
  - @lucid-evolution/wallet@0.1.0

## 0.1.0

### Minor Changes

- [#32](https://github.com/Anastasia-Labs/lucid-evolution/pull/32) [`bb295f2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bb295f204f91c4beec9a284bb7abff15e0e675b3) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - set the following packages to dependencies

  - @anastasia-labs/cardano-multiplatform-lib-nodejs
  - @emurgo/cardano-message-signing-nodejs

## 0.0.2

### Patch Changes

- Updated dependencies [[`4b81479`](https://github.com/Anastasia-Labs/lucid-evolution/commit/4b814794404f0ea5e64fa5f0840a2791e3fc17a0)]:
  - @lucid-evolution/bip39@0.1.0
  - @lucid-evolution/utils@0.1.0-alpha.0
  - @lucid-evolution/wallet@0.1.0-alpha.0

## 0.0.2-alpha.1

### Patch Changes

- Updated dependencies
- Updated dependencies
  - @lucid-evolution/wallet@0.1.0-alpha.0
  - @lucid-evolution/utils@0.1.0-alpha.0
  - @lucid-evolution/provider@0.0.1

## 0.0.2-alpha.0

### Patch Changes

- Updated dependencies
  - @lucid-evolution/sign_data@0.1.0-alpha.0
