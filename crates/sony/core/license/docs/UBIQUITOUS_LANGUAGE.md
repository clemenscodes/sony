# The ubiquitous language

| Word | What it means |
|---|---|
| Block | Sixteen bytes a cipher decrypts at once. |
| Borrow | The one a subtraction takes from the byte that follows in the order. |
| Cipher | The algorithm that decrypts bytes under a key. |
| Index | The position of a byte in a key. |
| Key | The secret bytes a cipher works with. |
| Klicensee | The sixteen bytes a license yields, which open the protected files of a purchase. |
| License | The sixteen bytes a purchase comes with, in one file. |
| License Error | The error of a license whose length is not sixteen bytes. |
| Mask | The sixteen bytes every round combines a key with by an exclusive or. |
| Mask Key | To combine every byte of a key with the mask by an exclusive or. |
| Mix Key | To combine every byte of a key with the byte in front of it in the order by an exclusive or. |
| Order | The order in which the sixteen bytes of a key change, a permutation of their positions. |
| Round | One pass of mask, mix and subtraction. A license yields its klicensee after five. |
| Seed | The sixteen bytes of a license after their decryption, the first step to the klicensee. |
| Sony Core License | The crate sony_core_license, the license of a purchase and its klicensee. |
| Subtract Subtrahend | To subtract the subtrahend from a key byte by byte, in the order, with a borrow. |
| Subtrahend | The sixteen bytes every round subtracts from a key. |
