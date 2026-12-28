# The vault

`Vault` contains every keyset this crate knows, and it selects one by the key revision and the program type
and by nothing else. The keys are those of `rpcs3/Crypto/key_vault.cpp`.

| Program type | Key revision |
|---|---|
| 8, an executable with a license | 0x01 |
| 4, an application | 0x01 |
| 8, an executable with a license | 0x1C |
| 4, an application | 0x04 |
| 4, an application | 0x1C |

`VaultError::Keyset` contains the revision and the program type the vault has no keyset for.
