# @lucid-evolution/experimental

## 0.1.3

### Patch Changes

- Updated dependencies [[`cb5b4f6`](https://github.com/Anastasia-Labs/lucid-evolution/commit/cb5b4f6675646931f6b8ca5ef80c5c498459dc55)]:
  - @lucid-evolution/cml@0.1.3

## 0.1.2

### Patch Changes

- Updated dependencies [[`b1c15de`](https://github.com/Anastasia-Labs/lucid-evolution/commit/b1c15dea1c18e45ba2c6a10d4f3117552d6671e5)]:
  - @lucid-evolution/cml@0.1.2

## 0.1.1

### Patch Changes

- Updated dependencies [[`ebb5f33`](https://github.com/Anastasia-Labs/lucid-evolution/commit/ebb5f3391335e0c91e2d46b4978738eb333293bc)]:
  - @lucid-evolution/cml@0.1.1

## 0.1.0

### Minor Changes

- [#752](https://github.com/Anastasia-Labs/lucid-evolution/pull/752) [`544ae00`](https://github.com/Anastasia-Labs/lucid-evolution/commit/544ae00309186ec335500c308078254594f4bcc0) Thanks [@colll78](https://github.com/colll78)! - Vendor cardano-multiplatform-lib as `@lucid-evolution/cml` and depend on it instead of `@anastasia-labs/cardano-multiplatform-lib-nodejs` and `-browser`. The API is unchanged. The Node build's wasm shadow stack is raised to 16 MiB so deeply nested Plutus data decodes; the browser build keeps the 1 MiB stack. Import CML from `@lucid-evolution/lucid` (or `@lucid-evolution/cml`): objects created by a separately installed `@anastasia-labs` CML belong to another wasm instance and cannot be passed to Lucid.

### Patch Changes

- Updated dependencies [[`544ae00`](https://github.com/Anastasia-Labs/lucid-evolution/commit/544ae00309186ec335500c308078254594f4bcc0), [`544ae00`](https://github.com/Anastasia-Labs/lucid-evolution/commit/544ae00309186ec335500c308078254594f4bcc0)]:
  - @lucid-evolution/cml@0.1.0

## 0.0.9

### Patch Changes

- [#641](https://github.com/Anastasia-Labs/lucid-evolution/pull/641) [`f8db6c3`](https://github.com/Anastasia-Labs/lucid-evolution/commit/f8db6c3d1c9e5f33a5a7d9db1a821034159d84ed) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update devnet struct; add devnet example

## 0.0.8

### Patch Changes

- [#639](https://github.com/Anastasia-Labs/lucid-evolution/pull/639) [`1a518d1`](https://github.com/Anastasia-Labs/lucid-evolution/commit/1a518d1590aaf308c9dbf595f0dc239435266e17) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update devnet files; update address and keyhash structs

## 0.0.7

### Patch Changes

- [#634](https://github.com/Anastasia-Labs/lucid-evolution/pull/634) [`3c97f3f`](https://github.com/Anastasia-Labs/lucid-evolution/commit/3c97f3f54313a6fb667ebf8905c2f3ff848579a1) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update eslint; add devnet (wip)

## 0.0.6

### Patch Changes

- [#610](https://github.com/Anastasia-Labs/lucid-evolution/pull/610) [`b240094`](https://github.com/Anastasia-Labs/lucid-evolution/commit/b240094b8ebea14a66a54581c1a42965e4b231f2) Thanks [@Drop-Table-Users](https://github.com/Drop-Table-Users)! - Add TransactionInput and TransactionHash CML equivalent types to experimental

- [#600](https://github.com/Anastasia-Labs/lucid-evolution/pull/600) [`9ffa264`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9ffa264741e8964e3fa10f6e877618785cc4824f) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add nominal types to all addresses

## 0.0.5

### Patch Changes

- [#596](https://github.com/Anastasia-Labs/lucid-evolution/pull/596) [`304f923`](https://github.com/Anastasia-Labs/lucid-evolution/commit/304f92323f27d2a9098897681182eb16e25b843c) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add nominal type to keyhash

## 0.0.4

### Patch Changes

- [#588](https://github.com/Anastasia-Labs/lucid-evolution/pull/588) [`fa2fd1d`](https://github.com/Anastasia-Labs/lucid-evolution/commit/fa2fd1dcceb88fdc83a70d4042d2b6e6f8f2e393) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - update data dependency; add missing fn

## 0.0.3

### Patch Changes

- [#582](https://github.com/Anastasia-Labs/lucid-evolution/pull/582) [`9bea5da`](https://github.com/Anastasia-Labs/lucid-evolution/commit/9bea5dab9676872daa54cb917b2db42e69ef1ce6) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - feat: improve module struct

- [#581](https://github.com/Anastasia-Labs/lucid-evolution/pull/581) [`e34ca6b`](https://github.com/Anastasia-Labs/lucid-evolution/commit/e34ca6bdf663ee31f1956d0e3a61b0a052d36faa) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - feat: improve constructor keyhash

- [#577](https://github.com/Anastasia-Labs/lucid-evolution/pull/577) [`129c5aa`](https://github.com/Anastasia-Labs/lucid-evolution/commit/129c5aa3e2bcdaa3e03485b8d8f60e928246fa91) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - feat: add credential, keyhash, scripthash effects

- [#583](https://github.com/Anastasia-Labs/lucid-evolution/pull/583) [`2e184bf`](https://github.com/Anastasia-Labs/lucid-evolution/commit/2e184bf2eb7cf276c2fbc13057aac6880f35e082) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - improve-module-struct-1

- [#584](https://github.com/Anastasia-Labs/lucid-evolution/pull/584) [`942dd99`](https://github.com/Anastasia-Labs/lucid-evolution/commit/942dd99bc3e4374b7a334b73ee2f0bbdb44e2a90) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add TSchema as module doc and update examples

## 0.0.2

### Patch Changes

- [#574](https://github.com/Anastasia-Labs/lucid-evolution/pull/574) [`af34a72`](https://github.com/Anastasia-Labs/lucid-evolution/commit/af34a72fffb6bc64714471f036f4402bab9f05e5) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - add address effect

## 0.0.1

### Patch Changes

- [#571](https://github.com/Anastasia-Labs/lucid-evolution/pull/571) [`a043c57`](https://github.com/Anastasia-Labs/lucid-evolution/commit/a043c573e18403dff7562a6a743d39073ede3068) Thanks [@solidsnakedev](https://github.com/solidsnakedev)! - first release
