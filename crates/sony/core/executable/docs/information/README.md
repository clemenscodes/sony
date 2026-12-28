# The information

The 64 bytes in front of the metadata. Under a free license they are decrypted with AES-128-CBC and the
klicensee first, and always with AES-256-CBC and the keyset. They contain the key and the vector of the
metadata.

Sixteen bytes in the middle and at the end are zero in every signed executable. Where they are not, the
keyset was the wrong one.
