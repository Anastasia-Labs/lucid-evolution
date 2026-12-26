# @lucid-evolution/utils

## 0.3.1

### Patch Changes

- Updated dependencies [[`cb5b4f6`](https://github.com/Anastasia-Labs/lucid-evolution/commit/cb5b4f6675646931f6b8ca5ef80c5c498459dc55)]:
  - @lucid-evolution/cml@0.1.3
  - @lucid-evolution/core-types@0.5.3
  - @lucid-evolution/core-utils@0.2.3
  - @lucid-evolution/plutus@0.2.3

## 0.3.0

### Minor Changes

- [#776](https://github.com/Anastasia-Labs/lucid-evolution/pull/776) [`659c1e8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/659c1e8e7a39c1786194aa046d0e4bda3143c8f2) Thanks [@colll78](https://github.com/colll78)! - `applyParamsToScript` now applies parameters with `apply_params_to_script` from `@lucid-evolution/uplc`, and `@lucid-evolution/utils` no longer depends on `@harmoniclabs/uplc` or `@harmoniclabs/plutus-data`. Each parameter is applied as a data constant holding its `Data.to` encoding. For some parameter shapes this gives different bytes than before, and so a different (correct) script hash:

  - Byte strings over 64 bytes are no longer truncated to their first 64 bytes.
  - Negative integers are encoded minimally (for example -24 as `37`, not `3817`).
  - Integers below -2^64 are now accepted; applying them used to throw.
  - Integers whose magnitude takes more than 64 bytes are written in chunks of at most 64 bytes, as `Data.to` writes them.

  Parameters of any other shape give the same bytes as before. This relies on `@lucid-evolution/uplc` 0.5.3, in which tag 102 Plutus Data constructors (indexes above 127) decode in the indefinite form.

## 0.2.7

### Patch Changes

- Updated dependencies [[`a1e17b8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a1e17b878940bdb1a2f80d68300ec5276d88c85f)]:
  - @lucid-evolution/uplc@0.5.3

## 0.2.6

### Patch Changes

- Updated dependencies [[`f2c178c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f2c178c9ec345f64b94dcb48e4f72d8e44f28f70)]:
  - @lucid-evolution/uplc@0.5.2

## 0.2.5

### Patch Changes

- Updated dependencies [[`6b7264c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6b7264c5d78263e39a7c4df07ad095af5f43b9cc)]:
  - @lucid-evolution/uplc@0.5.1

## 0.2.4

### Patch Changes

- Updated dependencies [[`863dc73`](https://github.com/Anastasia-Labs/lucid-evolution/commit/863dc73c66fa0297c1d6b3a15dfaa6d8f89f360d), [`9bee0d5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9bee0d54036b8cb8a765c2ea3bb5c44b3a9ed4a2), [`05bcd09`](https://github.com/Anastasia-Labs/lucid-evolution/commit/05bcd092ad9da63939a37eabc2bd7204ac85401c)]:
  - @lucid-evolution/uplc@0.5.0

## 0.2.3

### Patch Changes

- Updated dependencies [[`b1c15de`](https://github.com/Anastasia-Labs/lucid-evolution/commit/b1c15dea1c18e45ba2c6a10d4f3117552d6671e5)]:
  - @lucid-evolution/cml@0.1.2
  - @lucid-evolution/plutus@0.2.2
  - @lucid-evolution/core-types@0.5.2
  - @lucid-evolution/core-utils@0.2.2

## 0.2.2

### Patch Changes

- Updated dependencies [[`ae71a45`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ae71a459717eef04d148648f49500523f927702a)]:
  - @lucid-evolution/uplc@0.4.0

## 0.2.1

### Patch Changes

- [#755](https://github.com/Anastasia-Labs/lucid-evolution/pull/755) [`bd0591b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bd0591b0d3ae5424464f5f3082c7ab7d5b45614b) Thanks [@colll78](https://github.com/colll78)! - `drepIDToCredential` rejects CIP-129 DRep IDs whose header byte is not `0x22` (key hash) or `0x23` (script hash). It used to check only the DRep bit and the low two bits, so headers such as `0x20`, `0x32` and `0xa3` were accepted. The error names the ID and the header byte.

- [#755](https://github.com/Anastasia-Labs/lucid-evolution/pull/755) [`ebb5f33`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ebb5f3391335e0c91e2d46b4978738eb333293bc) Thanks [@colll78](https://github.com/colll78)! - Speed up importing Lucid, building transactions and running the emulator without changing the transactions built. Effect modules are imported by path, and DRep ids are parsed without loading `@cardano-sdk/core`, so importing Lucid takes about 430 ms instead of about 515 ms. Canonicalising a transaction is a single CML call (`Transaction.to_canonical_keeping_plutus_data`), about four times faster. Plutus schemas are built without cloning nested schemas. On Node, the emulator verifies vkey witnesses with the native Ed25519 (about three times faster), seed wallets derive their root key with the native PBKDF2, and hex is encoded and decoded with the native codec; other runtimes keep the existing code. In a benchmark of 24 transaction shapes, the geometric mean time to build a transaction fell by about a quarter (2.9 to 2.1 ms). Most of that is for wallets that hold many tokens, which take about 39% less time, and where simple payments and mints build about twice as fast; for an ada-only wallet the gain is about 12%. CML sizes packed change and output fees without rebuilding the transaction, hashes the keys of its maps (policy ids, asset names and the like) with foldhash instead of SipHash, and has a new `TransactionBuilder.has_redeemers`, so Lucid no longer builds a draft just to check for redeemers.

  `@lucid-evolution/utils` now depends on `@scure/base` for bech32, and `@cardano-sdk/core` is only a development dependency, used by its tests.

- Updated dependencies [[`ebb5f33`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ebb5f3391335e0c91e2d46b4978738eb333293bc)]:
  - @lucid-evolution/cml@0.1.1
  - @lucid-evolution/core-utils@0.2.1
  - @lucid-evolution/plutus@0.2.1
  - @lucid-evolution/core-types@0.5.1

## 0.2.0

### Minor Changes

- [#752](https://github.com/Anastasia-Labs/lucid-evolution/pull/752) [`544ae00`](https://github.com/Anastasia-Labs/lucid-evolution/commit/544ae00309186ec335500c308078254594f4bcc0) Thanks [@colll78](https://github.com/colll78)! - Vendor cardano-multiplatform-lib as `@lucid-evolution/cml` and depend on it instead of `@anastasia-labs/cardano-multiplatform-lib-nodejs` and `-browser`. The API is unchanged. The Node build's wasm shadow stack is raised to 16 MiB so deeply nested Plutus data decodes; the browser build keeps the 1 MiB stack. Import CML from `@lucid-evolution/lucid` (or `@lucid-evolution/cml`): objects created by a separately installed `@anastasia-labs` CML belong to another wasm instance and cannot be passed to Lucid.

### Patch Changes

- [#752](https://github.com/Anastasia-Labs/lucid-evolution/pull/752) [`544ae00`](https://github.com/Anastasia-Labs/lucid-evolution/commit/544ae00309186ec335500c308078254594f4bcc0) Thanks [@colll78](https://github.com/colll78)! - Make `complete()` faster for script transactions without changing the transactions it builds: CML no longer deep-copies the transaction builder to estimate fees, UTxO outputs are converted once per completion, coin selection builds its errors only on failure, and the Node build of CML is compiled for speed. A transaction spending 16 script UTxOs with 7.5 KB inline datums completes in about 16 ms instead of about 59 ms, and one with 300-integer datums in about 7 ms instead of about 17 ms.

- Updated dependencies [[`544ae00`](https://github.com/Anastasia-Labs/lucid-evolution/commit/544ae00309186ec335500c308078254594f4bcc0), [`544ae00`](https://github.com/Anastasia-Labs/lucid-evolution/commit/544ae00309186ec335500c308078254594f4bcc0)]:
  - @lucid-evolution/cml@0.1.0
  - @lucid-evolution/core-types@0.5.0
  - @lucid-evolution/core-utils@0.2.0
  - @lucid-evolution/plutus@0.2.0

## 0.1.76

### Patch Changes

- [#749](https://github.com/Anastasia-Labs/lucid-evolution/pull/749) [`9e2a10a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9e2a10af3ba1570af3a7890b154cb12646cac705) Thanks [@colll78](https://github.com/colll78)! - Stop deserializing and hashing the same script over and over. `validatorToScriptHash` (and with it `mintingPolicyToId`, `validatorToAddress` and `validatorToRewardAddress`), `toScriptRef` and `applyDoubleCborEncoding` remember their results for up to 4096 distinct scripts (64 MiB at most), so `readFrom` with reference scripts, `attach.*` and the actions that delayed completion replays reuse one hash and one decoded copy of each script instead of decoding it from hex on every call. `applyDoubleCborEncoding` now reads the CBOR headers to tell raw, single and double encoded scripts apart rather than trial-decoding the whole script with cbor-x, and returns byte-identical results. A `complete()` that reads six 10 KB PlutusV3 reference scripts and spends one input locked by each is about 35% faster, and about 30% faster when a RedeemerBuilder makes completion replay the actions.

  The new `scriptCborBytes(script)` returns the CBOR bytes CML reads for a script, and `ScriptCache` is the bounded table behind these caches. The emulator uses it for its reference script hashes, which used to be an unbounded `Map` keyed by script text: V8 hashes strings longer than 16383 characters by their length only, so a lookup among many same-length scripts compared each of them in full.

- [#749](https://github.com/Anastasia-Labs/lucid-evolution/pull/749) [`5ca7f92`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5ca7f925136d9c8054fe2986b612a8a269f77fa5) Thanks [@colll78](https://github.com/colll78)! - `getAddressDetails` parses an address once and dispatches on its kind instead of trying each address type in turn and catching the failures, and it memoizes up to 10,000 results. A first lookup of a bech32 address is several times faster, and a repeat lookup is about 900 times faster. Each call still returns a fresh object, and the output is unchanged for every address type.

- Updated dependencies [[`c3e264f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/c3e264fe17c058ef9a8a7b3296ce16fc6b3c74c0), [`66b728b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/66b728b6222d90b2da76b275d77bb3d5e9eb3b2b), [`b95feb8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/b95feb819f9860e7bf8da61118e52db738f4c8e0), [`d89f7e4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d89f7e4bb46bee3a3f782d39ba167b1622dfee62), [`636661e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/636661ec7fd9c42d9f9f5be393f961cb1ebf080f)]:
  - @lucid-evolution/uplc@0.3.0
  - @lucid-evolution/plutus@0.1.37
  - @lucid-evolution/core-types@0.4.0

## 0.1.75

### Patch Changes

- Updated dependencies [[`8e693eb`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8e693ebf6eb5f2b3788a13bad5f5d9550ee3b179)]:
  - @lucid-evolution/uplc@0.2.24

## 0.1.74

### Patch Changes

- [#730](https://github.com/Anastasia-Labs/lucid-evolution/pull/730) [`225af02`](https://github.com/Anastasia-Labs/lucid-evolution/commit/225af02091fb92b3cab5b8885160c50c2c1b8ee0) Thanks [@colll78](https://github.com/colll78)! - Free the CML wasm objects that transaction building, signing, UTxO conversion, Plutus data serialization, seed-wallet derivation and the emulator create internally instead of leaving them to the wasm-bindgen finalizer. Long-running processes that build many transactions no longer grow the CML wasm memory by hundreds of megabytes before a major GC happens to run the finalizers. Adds `withCMLScope` and `freeCML` to `@lucid-evolution/core-utils`. The emulator's `evaluateTx` now reads the redeemer index with `key.index()` instead of `Number(key.index)`.

- Updated dependencies [[`225af02`](https://github.com/Anastasia-Labs/lucid-evolution/commit/225af02091fb92b3cab5b8885160c50c2c1b8ee0)]:
  - @lucid-evolution/core-utils@0.1.17
  - @lucid-evolution/plutus@0.1.36

## 0.1.73

### Patch Changes

- Updated dependencies [[`c25e239`](https://github.com/Anastasia-Labs/lucid-evolution/commit/c25e2395f77b9048c45a8013d5db8337e594135a)]:
  - @lucid-evolution/uplc@0.2.23

## 0.1.72

### Patch Changes

- Updated dependencies [[`0354017`](https://github.com/Anastasia-Labs/lucid-evolution/commit/03540179acf391dc1bae7fb098a16ace472bc19e)]:
  - @lucid-evolution/core-types@0.3.0
  - @lucid-evolution/plutus@0.1.35

## 0.1.71

### Patch Changes

- Updated dependencies [[`0365cc5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0365cc5ef6e683863aa80306fc5ee5fa2407b00f)]:
  - @lucid-evolution/core-types@0.2.2
  - @lucid-evolution/plutus@0.1.34

## 0.1.70

### Patch Changes

- Updated dependencies [[`cf9ffe0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/cf9ffe046a39fdd6fd331b2ffd1f83b48a0934e6)]:
  - @lucid-evolution/core-types@0.2.1
  - @lucid-evolution/uplc@0.2.22
  - @lucid-evolution/plutus@0.1.33

## 0.1.69

### Patch Changes

- Updated dependencies [[`2b1557f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2b1557f3e1df1172da1f4472b92a73249071bd38), [`2b1557f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2b1557f3e1df1172da1f4472b92a73249071bd38)]:
  - @lucid-evolution/core-types@0.2.0
  - @lucid-evolution/plutus@0.1.32

## 0.1.68

### Patch Changes

- Updated dependencies [[`775c4e9`](https://github.com/Anastasia-Labs/lucid-evolution/commit/775c4e94b1306f440b4170eee07cf63c48c0119f)]:
  - @lucid-evolution/core-types@0.1.24
  - @lucid-evolution/plutus@0.1.31

## 0.1.67

### Patch Changes

- [`3c2bce0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/3c2bce05f10f14eb436b5d7c1f0301774f89524e) Thanks [@colll78](https://github.com/colll78)! - Release the latest main branch fixes for provider cost models and the UPLC dependency update. This also bumps lucid so consumers receive the updated internal package versions.

- Updated dependencies [[`3c2bce0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/3c2bce05f10f14eb436b5d7c1f0301774f89524e)]:
  - @lucid-evolution/core-types@0.1.23
  - @lucid-evolution/uplc@0.2.21
  - @lucid-evolution/plutus@0.1.30

## 0.1.66

### Patch Changes

- Updated dependencies [[`0afcc62`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0afcc62228428beb3d47b66f63fa9d8becb07f10)]:
  - @lucid-evolution/uplc@0.2.20

## 0.1.65

### Patch Changes

- [#538](https://github.com/Anastasia-Labs/lucid-evolution/pull/538) [`9503425`](https://github.com/Anastasia-Labs/lucid-evolution/commit/95034257fb3edda5605a76054fdfc70d51640441) Thanks [@hadelive](https://github.com/hadelive)! - expose drepIDToCredential

## 0.1.64

### Patch Changes

- Updated dependencies [[`2335ef1`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2335ef101f8a5d2a92324c7fd8536d5d8927531e), [`09a41ae`](https://github.com/Anastasia-Labs/lucid-evolution/commit/09a41ae8b7030dd3f4e04d6721e1d9fa77e02b12)]:
  - @lucid-evolution/core-types@0.1.22
  - @lucid-evolution/uplc@0.2.19
  - @lucid-evolution/plutus@0.1.29

## 0.1.63

### Patch Changes

- [#472](https://github.com/Anastasia-Labs/lucid-evolution/pull/472) [`0342519`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0342519266ca6ff9e96c1e646f7150b78ba095a8) Thanks [@hadelive](https://github.com/hadelive)! - support esd,cjs

## 0.1.62

### Patch Changes

- [#459](https://github.com/Anastasia-Labs/lucid-evolution/pull/459) [`59b51f9`](https://github.com/Anastasia-Labs/lucid-evolution/commit/59b51f96f4201d464b91ec44467963789f7b9983) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - UTXO handling to normalize entries containing both a `datum` and `datumHash`.
  The `datum` field is now removed when a `datumHash` is present to ensure consistency and avoid errors during transaction evaluation.

## 0.1.61

### Patch Changes

- [#452](https://github.com/Anastasia-Labs/lucid-evolution/pull/452) [`9e8cfc6`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9e8cfc6c47fb3d6e45f397f944321c2fe5cf610a) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - use addressFromHexOrBech32 in getAddressDetails

## 0.1.60

### Patch Changes

- [#443](https://github.com/Anastasia-Labs/lucid-evolution/pull/443) [`dd3bd77`](https://github.com/Anastasia-Labs/lucid-evolution/commit/dd3bd772f59fc774c32b140e1e06314df2c69e4b) Thanks [@nikhils9](https://github.com/nikhils9)! - Fix `unixTimeToSlot` for Custom network

- Updated dependencies [[`a375179`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a375179960e0d17a17d97474c53b9f285c9d5ad0)]:
  - @lucid-evolution/uplc@0.2.18

## 0.1.59

### Patch Changes

- [#423](https://github.com/Anastasia-Labs/lucid-evolution/pull/423) [`d51efd2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d51efd29f9b8637b9ec05e4ee8556451727a3442) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - enforce single encoding for tx evaluation in providerrs; fix blockfrost redeemer labels

## 0.1.58

### Patch Changes

- [#420](https://github.com/Anastasia-Labs/lucid-evolution/pull/420) [`f8bf954`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f8bf954959518f3dd96837a619cd96c6d3048944) Thanks [@hadelive](https://github.com/hadelive)! - fix double cbor encoding

## 0.1.57

### Patch Changes

- [#418](https://github.com/Anastasia-Labs/lucid-evolution/pull/418) [`45a541f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/45a541ff10fd8ddf21036848c7b67e380e36518f) Thanks [@hadelive](https://github.com/hadelive)! - double cbor encoding

## 0.1.56

### Patch Changes

- [#407](https://github.com/Anastasia-Labs/lucid-evolution/pull/407) [`7857343`](https://github.com/Anastasia-Labs/lucid-evolution/commit/785734347e5b4d99a20866f715884f5c7e9a2d0c) Thanks [@fabianbormann](https://github.com/fabianbormann)! - ensure lovelace amounts use BigInt type

- [#410](https://github.com/Anastasia-Labs/lucid-evolution/pull/410) [`2ef5e3c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2ef5e3c166799e3d7eeeb642205a33a27ab2c324) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - supports single and double cbor encoding

## 0.1.55

### Patch Changes

- [#406](https://github.com/Anastasia-Labs/lucid-evolution/pull/406) [`18c3c4d`](https://github.com/Anastasia-Labs/lucid-evolution/commit/18c3c4d3676fa12d631b177116d93c35896ecea4) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix cbor encoding/decoding in browser, installed cbor-x

## 0.1.54

### Patch Changes

- [#402](https://github.com/Anastasia-Labs/lucid-evolution/pull/402) [`f304a79`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f304a798fbc0b48e5005867bea103ce4046608d6) Thanks [@hadelive](https://github.com/hadelive)! - cjs compatible

## 0.1.53

### Patch Changes

- [#383](https://github.com/Anastasia-Labs/lucid-evolution/pull/383) [`0baf07f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0baf07fa5c0affadabdc7b8b581d3e4c6260960f) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - Make I/O-bound computations optional by allowing preset protocol parameters during Lucid initialization and preset wallet UTXOs during transaction building. Updated Effect library to the latest version.

## 0.1.52

### Patch Changes

- [#380](https://github.com/Anastasia-Labs/lucid-evolution/pull/380) [`ca75789`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ca75789d60316387b08404d25d6181921e3b9c9a) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add applyDoubleCborEncoding to applyParamsToScript

## 0.1.51

### Patch Changes

- Updated dependencies [[`974c5ef`](https://github.com/Anastasia-Labs/lucid-evolution/commit/974c5efb56db592ed4bc3c84ca3b5a4659182a51)]:
  - @lucid-evolution/plutus@0.1.28

## 0.1.50

### Patch Changes

- Updated dependencies [[`310559c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/310559c2241c3fd4564b33db8f46fd2fc1d5e936)]:
  - @lucid-evolution/uplc@0.2.17

## 0.1.49

### Patch Changes

- Updated dependencies [[`33135ed`](https://github.com/Anastasia-Labs/lucid-evolution/commit/33135ed8532a3140025751cbc7e1b7efae74545d)]:
  - @lucid-evolution/uplc@0.2.16

## 0.1.48

### Patch Changes

- [#337](https://github.com/Anastasia-Labs/lucid-evolution/pull/337) [`ad4e56f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ad4e56f9556e99b6b534dd476ca5fc38f6fcd3d6) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update aiken uplc to 1.1.3; add redeemer utils; update redeemer types

- Updated dependencies [[`ad4e56f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ad4e56f9556e99b6b534dd476ca5fc38f6fcd3d6)]:
  - @lucid-evolution/core-types@0.1.21
  - @lucid-evolution/uplc@0.2.15
  - @lucid-evolution/plutus@0.1.27

## 0.1.47

### Patch Changes

- Updated dependencies [[`2e25677`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2e256779181e0f79ccbf0f1eaaae432795d4315d)]:
  - @lucid-evolution/uplc@0.2.14

## 0.1.46

### Patch Changes

- [#333](https://github.com/Anastasia-Labs/lucid-evolution/pull/333) [`d0ae360`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d0ae360e432822796f8db9e985a894f17bf385b9) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add canonical format

## 0.1.45

### Patch Changes

- Updated dependencies [[`95e9d98`](https://github.com/Anastasia-Labs/lucid-evolution/commit/95e9d983692e15ac114c2b4cf3496f6854d23bed)]:
  - @lucid-evolution/uplc@0.2.13

## 0.1.44

### Patch Changes

- [#321](https://github.com/Anastasia-Labs/lucid-evolution/pull/321) [`5869fe7`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5869fe7e5f99892988f7f372beae004035e31179) Thanks [@hadelive](https://github.com/hadelive)! - fix register drep required wits

- Updated dependencies [[`5869fe7`](https://github.com/Anastasia-Labs/lucid-evolution/commit/5869fe7e5f99892988f7f372beae004035e31179)]:
  - @lucid-evolution/core-types@0.1.20
  - @lucid-evolution/core-utils@0.1.16
  - @lucid-evolution/plutus@0.1.26

## 0.1.43

### Patch Changes

- Updated dependencies [[`93e4784`](https://github.com/Anastasia-Labs/lucid-evolution/commit/93e4784b3397a13b197b04c4de897c455ae62088)]:
  - @lucid-evolution/core-types@0.1.19
  - @lucid-evolution/plutus@0.1.25

## 0.1.42

### Patch Changes

- [#308](https://github.com/Anastasia-Labs/lucid-evolution/pull/308) [`2afc548`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2afc5485d65c7811a66339daa4c90493026cf51e) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add governance modules

- Updated dependencies [[`2afc548`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2afc5485d65c7811a66339daa4c90493026cf51e)]:
  - @lucid-evolution/core-types@0.1.18
  - @lucid-evolution/plutus@0.1.24

## 0.1.41

### Patch Changes

- [#309](https://github.com/Anastasia-Labs/lucid-evolution/pull/309) [`8ddb8c0`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8ddb8c0381eb4e0a63715a6abd4aeb77bbd3c162) Thanks [@hadelive](https://github.com/hadelive)! - remove CSL dependency

- [#303](https://github.com/Anastasia-Labs/lucid-evolution/pull/303) [`020ba4f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/020ba4fc869a8b41480241ced40ff827e837ab31) Thanks [@keyan-m](https://github.com/keyan-m)! - removal of asset units with 0 quantity affter `addAssets`

## 0.1.40

### Patch Changes

- [#302](https://github.com/Anastasia-Labs/lucid-evolution/pull/302) [`156c054`](https://github.com/Anastasia-Labs/lucid-evolution/commit/156c0546b15c8ea8d8a8c7c3eb1ba5d78ed60fc1) Thanks [@hadelive](https://github.com/hadelive)! - enable plutusV3

- Updated dependencies [[`156c054`](https://github.com/Anastasia-Labs/lucid-evolution/commit/156c0546b15c8ea8d8a8c7c3eb1ba5d78ed60fc1)]:
  - @lucid-evolution/uplc@0.2.12

## 0.1.39

### Patch Changes

- [#298](https://github.com/Anastasia-Labs/lucid-evolution/pull/298) [`22a9c9c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/22a9c9ceda21cad992727e3f46ae5dea89a0fe7e) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update datum serialization to cardano_node_format() (indefinite length notation)

- [#299](https://github.com/Anastasia-Labs/lucid-evolution/pull/299) [`083f991`](https://github.com/Anastasia-Labs/lucid-evolution/commit/083f991af49b1dcfe51267bf186db5100136de1d) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix validatorToScriptHash

- Updated dependencies [[`22a9c9c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/22a9c9ceda21cad992727e3f46ae5dea89a0fe7e)]:
  - @lucid-evolution/core-types@0.1.17
  - @lucid-evolution/core-utils@0.1.15
  - @lucid-evolution/plutus@0.1.23

## 0.1.38

### Patch Changes

- [#285](https://github.com/Anastasia-Labs/lucid-evolution/pull/285) [`59a15c8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/59a15c83e16c1bf22a44e1e05ff7480ef39cb631) Thanks [@hadelive](https://github.com/hadelive)! - bump cml to 6.0.1-2

- Updated dependencies [[`59a15c8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/59a15c83e16c1bf22a44e1e05ff7480ef39cb631)]:
  - @lucid-evolution/core-types@0.1.16
  - @lucid-evolution/core-utils@0.1.14
  - @lucid-evolution/plutus@0.1.22

## 0.1.37

### Patch Changes

- [#268](https://github.com/Anastasia-Labs/lucid-evolution/pull/268) [`f8f905a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f8f905aeda20b30a03ba69e4b062a80a7a5be7de) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update providers structure and improve side effects

- Updated dependencies [[`f8f905a`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f8f905aeda20b30a03ba69e4b062a80a7a5be7de)]:
  - @lucid-evolution/core-types@0.1.15
  - @lucid-evolution/plutus@0.1.21

## 0.1.36

### Patch Changes

- [#258](https://github.com/Anastasia-Labs/lucid-evolution/pull/258) [`8372b50`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8372b50972bd99d5cfe122ebb0bfb98908484e0d) Thanks [@hadelive](https://github.com/hadelive)! - fix emulator submitTx function

- Updated dependencies [[`8372b50`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8372b50972bd99d5cfe122ebb0bfb98908484e0d)]:
  - @lucid-evolution/core-types@0.1.14
  - @lucid-evolution/plutus@0.1.20

## 0.1.35

### Patch Changes

- [#226](https://github.com/Anastasia-Labs/lucid-evolution/pull/226) [`344b8cb`](https://github.com/Anastasia-Labs/lucid-evolution/commit/344b8cbf376d59fd1b6fbf9a17ab892559bf325f) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix applyParamsToScript; normalize providers test; fix evaluateTx for spent transacions; fix kupmios awaitTx

## 0.1.34

### Patch Changes

- [#233](https://github.com/Anastasia-Labs/lucid-evolution/pull/233) [`803086b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/803086be99793f334b8c82eb2edd739b3e57ba37) Thanks [@nikhils9](https://github.com/nikhils9)! - Fix reference script fee issues with coin selection

## 0.1.33

### Patch Changes

- Updated dependencies [[`7c25501`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7c25501e5f11af8d4a1b2e36d3430bf638cb1eed)]:
  - @lucid-evolution/core-utils@0.1.13
  - @lucid-evolution/plutus@0.1.19

## 0.1.32

### Patch Changes

- Updated dependencies [[`aec1ccd`](https://github.com/Anastasia-Labs/lucid-evolution/commit/aec1ccd7659e17c07b677f1649977590b830c6bc), [`18dea56`](https://github.com/Anastasia-Labs/lucid-evolution/commit/18dea561759ad569e02af252a89c774e53b74dd7)]:
  - @lucid-evolution/core-types@0.1.13
  - @lucid-evolution/core-utils@0.1.12
  - @lucid-evolution/plutus@0.1.18

## 0.1.31

### Patch Changes

- Updated dependencies [[`c96eda2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/c96eda240092a640f0884a8e3071fc5a31b89fcf)]:
  - @lucid-evolution/uplc@0.2.11

## 0.1.30

### Patch Changes

- Updated dependencies [[`f99d031`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f99d031bd6ccbeffddd01e3ebf869a04978ba4e6)]:
  - @lucid-evolution/core-utils@0.1.11
  - @lucid-evolution/plutus@0.1.17

## 0.1.29

### Patch Changes

- [#208](https://github.com/Anastasia-Labs/lucid-evolution/pull/208) [`10d9f80`](https://github.com/Anastasia-Labs/lucid-evolution/commit/10d9f80695928675061fc15b9b18b1c93fb9bb4f) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - deprecate @lucid-evolution/bip39, use bip39 package instead (browser/node compatible)

- Updated dependencies [[`bf2341f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bf2341f5a5d541fe2ca468fa512e009ab32a1346), [`dc8dc0c`](https://github.com/Anastasia-Labs/lucid-evolution/commit/dc8dc0c76cf2f9666f7e4c6a2452911f4ea6b007)]:
  - @lucid-evolution/core-utils@0.1.10
  - @lucid-evolution/uplc@0.2.10
  - @lucid-evolution/plutus@0.1.16

## 0.1.28

### Patch Changes

- [#195](https://github.com/Anastasia-Labs/lucid-evolution/pull/195) [`e281b5b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e281b5bfe5da9a02e3cda35668c3a3eb18f20092) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add refscript fee to preview

- Updated dependencies [[`e281b5b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e281b5bfe5da9a02e3cda35668c3a3eb18f20092)]:
  - @lucid-evolution/core-types@0.1.12
  - @lucid-evolution/core-utils@0.1.9
  - @lucid-evolution/plutus@0.1.15
  - @lucid-evolution/bip39@0.2.11

## 0.1.27

### Patch Changes

- [#183](https://github.com/Anastasia-Labs/lucid-evolution/pull/183) [`8ab1875`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8ab187531e496bd764651328088e99fc09304ca3) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - cleanup tsconfig.json files, use base.json from typescript-config package as extends property

- Updated dependencies [[`8ab1875`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8ab187531e496bd764651328088e99fc09304ca3)]:
  - @lucid-evolution/core-types@0.1.11
  - @lucid-evolution/core-utils@0.1.8
  - @lucid-evolution/plutus@0.1.14
  - @lucid-evolution/bip39@0.2.10
  - @lucid-evolution/crc8@0.1.8
  - @lucid-evolution/uplc@0.2.9

## 0.1.26

### Patch Changes

- [#169](https://github.com/Anastasia-Labs/lucid-evolution/pull/169) [`6282481`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6282481a2183cfa1a3deec025552d7432cb35869) Thanks [@nikhils9](https://github.com/nikhils9)! - Auto populate input indices

- Updated dependencies [[`6282481`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6282481a2183cfa1a3deec025552d7432cb35869)]:
  - @lucid-evolution/core-types@0.1.10
  - @lucid-evolution/plutus@0.1.13

## 0.1.25

### Patch Changes

- Updated dependencies [[`def34e8`](https://github.com/Anastasia-Labs/lucid-evolution/commit/def34e800af761abcd7b85ba4c6b7c65219d1891)]:
  - @lucid-evolution/bip39@0.2.9

## 0.1.24

### Patch Changes

- [#177](https://github.com/Anastasia-Labs/lucid-evolution/pull/177) [`f794a5b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f794a5bbec7d1ae39135495827ccca91e9ac9da6) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add calculateMinLovelaceFromUTxO

## 0.1.23

### Patch Changes

- Updated dependencies [[`26dc344`](https://github.com/Anastasia-Labs/lucid-evolution/commit/26dc34466e74a8af6b6952dcd705d6f67f9660d0)]:
  - @lucid-evolution/uplc@0.2.8

## 0.1.22

### Patch Changes

- [#164](https://github.com/Anastasia-Labs/lucid-evolution/pull/164) [`7a8956f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7a8956f95a4ae08e520a8a5f0b0ea4a3eabe869a) Thanks [@itsmestale](https://github.com/itsmestale)! - -
  - remove nativeFromJson and nativeJSFromJSon, use scriptFromNative instead
  - add scriptFromCMLNative for CML Native type
  - add parseCMLNative
  - remove native.ts from lucid package
  - reallocate native.test.ts file to utils package
- Updated dependencies [[`7a8956f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/7a8956f95a4ae08e520a8a5f0b0ea4a3eabe869a)]:
  - @lucid-evolution/core-types@0.1.9
  - @lucid-evolution/plutus@0.1.12

## 0.1.21

### Patch Changes

- [#158](https://github.com/Anastasia-Labs/lucid-evolution/pull/158) [`e63c233`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e63c2334a86a50c3ff9e95a142a9299ed76059a3) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix coreToUtxo

## 0.1.20

### Patch Changes

- [#144](https://github.com/Anastasia-Labs/lucid-evolution/pull/144) [`ed554c4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ed554c45ed4664568af31a6c1cecb2eb5464cab5) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add metadata endpoint

- Updated dependencies [[`ed554c4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ed554c45ed4664568af31a6c1cecb2eb5464cab5)]:
  - @lucid-evolution/core-types@0.1.8
  - @lucid-evolution/core-utils@0.1.7
  - @lucid-evolution/plutus@0.1.11
  - @lucid-evolution/bip39@0.2.8
  - @lucid-evolution/crc8@0.1.7
  - @lucid-evolution/uplc@0.2.7

## 0.1.19

### Patch Changes

- [#151](https://github.com/Anastasia-Labs/lucid-evolution/pull/151) [`5760851`](https://github.com/Anastasia-Labs/lucid-evolution/commit/57608517cd86e8e72b577fc34f5ae0d3d37f9a74) Thanks [@nikhils9](https://github.com/nikhils9)! - Fixes to support UTF-8 incompatible asset names

## 0.1.18

### Patch Changes

- Updated dependencies [[`eef3d42`](https://github.com/Anastasia-Labs/lucid-evolution/commit/eef3d421b4cdf12638169ece49e4c00fce6e3356)]:
  - @lucid-evolution/core-types@0.1.7
  - @lucid-evolution/uplc@0.2.6
  - @lucid-evolution/plutus@0.1.10

## 0.1.17

### Patch Changes

- [#136](https://github.com/Anastasia-Labs/lucid-evolution/pull/136) [`c35f159`](https://github.com/Anastasia-Labs/lucid-evolution/commit/c35f159e0446b53fb6f91494b4c0da6587dcf32b) Thanks [@nikhils9](https://github.com/nikhils9)! - Coin selection fixes and few updates

## 0.1.16

### Patch Changes

- [#137](https://github.com/Anastasia-Labs/lucid-evolution/pull/137) [`aeb4bba`](https://github.com/Anastasia-Labs/lucid-evolution/commit/aeb4bba266fdeab1e47d3911413f30e749bfe564) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add collateral coin selection

## 0.1.15

### Patch Changes

- [#126](https://github.com/Anastasia-Labs/lucid-evolution/pull/126) [`11eb043`](https://github.com/Anastasia-Labs/lucid-evolution/commit/11eb043bb7ecf2b0913c6edc1642c7b50808cab5) Thanks [@nikhils9](https://github.com/nikhils9)! - Fix assetsToValue to support non UTF-8 Asset Names

## 0.1.14

### Patch Changes

- [#124](https://github.com/Anastasia-Labs/lucid-evolution/pull/124) [`25b0416`](https://github.com/Anastasia-Labs/lucid-evolution/commit/25b0416e597edb44bf160c1d3086041b7b4117ff) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - remove toSorted function, use normal sort

## 0.1.13

### Patch Changes

- [#121](https://github.com/Anastasia-Labs/lucid-evolution/pull/121) [`a84ac5f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a84ac5f8dcaf699fa5e19ec55b9716a881d649bd) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - selecting utxos can be done to ordered/unordered list

## 0.1.12

### Patch Changes

- [#119](https://github.com/Anastasia-Labs/lucid-evolution/pull/119) [`d0446f2`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d0446f2e2ce9d91e6e514cba97c9ba101c83b66b) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add coin selection algorithm, input selection is done in descending order

## 0.1.11

### Patch Changes

- [#117](https://github.com/Anastasia-Labs/lucid-evolution/pull/117) [`a5cfe27`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a5cfe27dce663f84d07cd0e18ff7f011612e0d59) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add applyParamsToScript; add contract specs using aiken

## 0.1.10

### Patch Changes

- [#110](https://github.com/Anastasia-Labs/lucid-evolution/pull/110) [`d3268d5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/d3268d5886cae2c5619ed409ec53458b1fbd426f) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - improve pay module when dealing with Assets

## 0.1.9

### Patch Changes

- [#91](https://github.com/Anastasia-Labs/lucid-evolution/pull/91) [`05a492f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/05a492ff90199758088bcc6536cc62f5f85040a8) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add browser support

- Updated dependencies [[`05a492f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/05a492ff90199758088bcc6536cc62f5f85040a8)]:
  - @lucid-evolution/core-types@0.1.6
  - @lucid-evolution/core-utils@0.1.6
  - @lucid-evolution/plutus@0.1.9
  - @lucid-evolution/bip39@0.2.7
  - @lucid-evolution/crc8@0.1.6

## 0.1.8

### Patch Changes

- [#86](https://github.com/Anastasia-Labs/lucid-evolution/pull/86) [`6eacab5`](https://github.com/Anastasia-Labs/lucid-evolution/commit/6eacab5c108485877879a2deffd2f8a1369ac172) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - - fix: use TransactionOutputBuilder.() instead of TransactionOutput.new()

  - test: enable all preprod tests
  - test: update test
  - refactor: code structure
  - test: add hello contract test using retry implementation

- [#86](https://github.com/Anastasia-Labs/lucid-evolution/pull/86) [`a8abb5d`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a8abb5df4b6d233e314a36f0948c95ab15f784bb) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - refactor code

## 0.1.7

### Patch Changes

- [#84](https://github.com/Anastasia-Labs/lucid-evolution/pull/84) [`2fb5635`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2fb56356fbdfc41c5dc7328456559c8aaf8dbf15) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - - refactor: fetch wallet utxos only once
  - refactor: change code structure
  - refactor: move CML to core file
  - refactor: set core file for CML lib
  - build(upgrade): bump packages version
- Updated dependencies [[`2fb5635`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2fb56356fbdfc41c5dc7328456559c8aaf8dbf15)]:
  - @lucid-evolution/core-types@0.1.5
  - @lucid-evolution/core-utils@0.1.5
  - @lucid-evolution/plutus@0.1.8
  - @lucid-evolution/bip39@0.2.6
  - @lucid-evolution/crc8@0.1.5

## 0.1.6

### Patch Changes

- [#76](https://github.com/Anastasia-Labs/lucid-evolution/pull/76) [`ed27a6f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ed27a6fe707767dfc9332e242a8af939fc286db2) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - bump versions

## 0.1.5

### Patch Changes

- [#72](https://github.com/Anastasia-Labs/lucid-evolution/pull/72) [`459df3e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/459df3e95fd55ccdf48fc9cd63e850c053d2f470) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - bump all packages

- Updated dependencies [[`459df3e`](https://github.com/Anastasia-Labs/lucid-evolution/commit/459df3e95fd55ccdf48fc9cd63e850c053d2f470)]:
  - @lucid-evolution/bip39@0.2.5
  - @lucid-evolution/core-types@0.1.4
  - @lucid-evolution/core-utils@0.1.4
  - @lucid-evolution/crc8@0.1.4
  - @lucid-evolution/plutus@0.1.7

## 0.1.4

### Patch Changes

- [#51](https://github.com/Anastasia-Labs/lucid-evolution/pull/51) [`bcda3fc`](https://github.com/Anastasia-Labs/lucid-evolution/commit/bcda3fc3ca9dc13e93ef95929af2fe6fd0937e60) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - Introduced a new function, applyDoubleCborEncoding, which offers double bytestring encoding capability to scripts.
  Notably, this function was previously dependent on `lucid-cardano`, but now our package is completely detached from it.
- Updated dependencies [[`70a5b80`](https://github.com/Anastasia-Labs/lucid-evolution/commit/70a5b809903f1e0dbef96ff6e5d32d8507ed442d), [`8522fa7`](https://github.com/Anastasia-Labs/lucid-evolution/commit/8522fa7a09cdec0cdd240fd76230b3dd0ce1b2a6)]:
  - @lucid-evolution/bip39@0.2.4

## 0.1.3

### Patch Changes

- [#49](https://github.com/Anastasia-Labs/lucid-evolution/pull/49) [`484a3c6`](https://github.com/Anastasia-Labs/lucid-evolution/commit/484a3c6bf273cedc0aa914eccebb4d78d633bdf4) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - - bump CMl version 5.2
  - remove toCMLTransactionHash , use CML.hash_transaction which is the fixed function from CML 5.2
- Updated dependencies [[`484a3c6`](https://github.com/Anastasia-Labs/lucid-evolution/commit/484a3c6bf273cedc0aa914eccebb4d78d633bdf4)]:
  - @lucid-evolution/core-types@0.1.3
  - @lucid-evolution/core-utils@0.1.3
  - @lucid-evolution/plutus@0.1.6
  - @lucid-evolution/bip39@0.2.3
  - @lucid-evolution/crc8@0.1.3

## 0.1.2

### Patch Changes

- [#47](https://github.com/Anastasia-Labs/lucid-evolution/pull/47) [`67b178b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/67b178be520f53fe6901cac2c8573170408f861a) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - move key packages to dependencies

- Updated dependencies [[`67b178b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/67b178be520f53fe6901cac2c8573170408f861a)]:
  - @lucid-evolution/core-types@0.1.2
  - @lucid-evolution/core-utils@0.1.2
  - @lucid-evolution/plutus@0.1.5
  - @lucid-evolution/bip39@0.2.2
  - @lucid-evolution/crc8@0.1.2

## 0.1.1

### Patch Changes

- [#45](https://github.com/Anastasia-Labs/lucid-evolution/pull/45) [`0f2e140`](https://github.com/Anastasia-Labs/lucid-evolution/commit/0f2e1404e4a476b5003f2937c01943ffd536fbd4) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add dual export

## 0.1.0

### Minor Changes

- [#36](https://github.com/Anastasia-Labs/lucid-evolution/pull/36) [`fea08c4`](https://github.com/Anastasia-Labs/lucid-evolution/commit/fea08c44cdc52e58ed7a20ab4dc2566e708e8a21) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - fix building

## 0.1.0-alpha.0

### Minor Changes

- add toCMLTransactionHash function
