# The ubiquitous language

| Word | What it means |
|---|---|
| Authentication Code | The sixteen bytes an AES-CMAC of the message under the decrypted klicensee yields, which only the right klicensee does. |
| Block | One part of a protected file, encrypted on its own. |
| Code | The module of the authentication code. |
| Digest | The sixteen bytes of a hash. |
| Edata | A protected file, which only a license opens. It names the content it belongs to, and its hash shows whether a klicensee is the right one. |
| Edata Error | The error of a protected file: its header is wrong, or the klicensee does not open it. |
| Field | One part of a header, big endian, with a fixed count of bytes. |
| Flag | One bit of a field whose bits each have a meaning of their own. |
| Hash | The sixteen bytes in the header of a protected file that only the right klicensee yields. |
| Header | The first bytes of a protected file, which state its content, its lengths and its hash. |
| Header Error | The error of a header whose magic, length, version, license, flags or content identifier is wrong. |
| Key | The sixteen bytes the klicensee is decrypted under, which yields the key of the authentication code. |
| Klicensee | The error of a klicensee that does not open the protected file. |
| Letter | A visible character of ASCII, the only bytes but zero a content identifier contains. |
| License | What opens a protected file, a license file or a license for everybody. |
| Magic | The four bytes a file of a format begins with. |
| Message | The part of a header the authentication code is computed from. |
| Sony Core Edata | The crate sony_core_edata, the protected file of a purchase. |
| Version | The version of the format a protected file states. |
