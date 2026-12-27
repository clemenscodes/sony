# The ubiquitous language

| Word | What it means |
|---|---|
| Authentication Code | The computation of the hash of a protected file, an AES-CMAC under the decrypted klicensee. |
| Digest | The sixteen bytes of a hash. |
| Edata | A protected file, which only a license opens. It names the content it belongs to, and its hash shows whether a klicensee is the right one. |
| Edata Error | The error of a protected file: its header is wrong, or the klicensee does not open it. |
| Field | One part of a header, big endian, with a fixed count of bytes. |
| Flag | One bit of a field whose bits each have a meaning of their own. |
| Hash | The sixteen bytes in the header of a protected file that only the right klicensee yields. |
| Header | The first bytes of a protected file, which state its content, its lengths and its hash. |
| Header Error | The error of a header whose magic, length, version, license, flags or content identifier is wrong. |
| Magic | The four bytes a file of a format begins with. |
| Sony Core Edata | The crate sony_core_edata, the protected file of a purchase. |
| Verify Hash | To compute the hash of a protected file with a klicensee and compare it with the hash in the header. |
| Version | The version of the format a protected file states. |
| Word | A field of eight bytes. |
