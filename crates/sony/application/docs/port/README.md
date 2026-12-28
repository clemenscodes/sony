# The ports

| Port | What it does | Adapter |
|---|---|---|
| `authentication_code::AuthenticationCode` | Computes the code of a message | `sony_infrastructure_authentication_code_cmac` |
| `block_cipher::BlockCipher` | Decrypts one block | `sony_infrastructure_block_cipher_aes` |
| `chain_cipher::ChainCipher` | Decrypts a chain of blocks | `sony_infrastructure_chain_cipher_cbc` |
| `compression::Compression` | Packs and unpacks bytes | `sony_infrastructure_compression_flate2` |
| `message_digest::MessageDigest` | Computes the SHA-1 digest of a message | `sony_infrastructure_message_digest_sha1` |
| `path_digest::PathDigest` | Computes the MD5 digest of a path | `sony_infrastructure_path_digest_md5` |
| `stream_cipher::StreamCipher` | Combines bytes with a stream | `sony_infrastructure_stream_cipher_ctr` |

The key of a chain is a `ChainKey` of sixteen or of thirty two bytes. `CompressionError::Packing`
contains the count of the packed bytes that did not unpack or that unpack to more than the ceiling.
