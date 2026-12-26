---
"@lucid-evolution/cml": patch
"@lucid-evolution/wallet": patch
---

Read native scripts with a negative `n of k` count, which the ledger allows, and native scripts of any nesting depth. A count above the signed 64-bit maximum, and a script list that ends before its declared length, are now refused, as the ledger does.

Seed wallets sign for their keys in every native script of a transaction. They used to stop looking after the first script that holds others.
