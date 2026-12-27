# The klicensee

A klicensee follows from its license and from nothing else.

First the sixteen bytes are decrypted once under AES-128 with a key that is the same for every license.
Then five rounds follow, and each one passes over the sixteen bytes three times:

1. An exclusive or with a mask.
2. Backwards, an exclusive or of every byte with the one in front of it in the order.
3. The subtraction of a second table, with a borrow from one byte to the next.

Every pass follows one order, a permutation of the sixteen positions. RPCS3 names the key and the three
tables `RAP_KEY`, `RAP_PBOX`, `RAP_E1` and `RAP_E2` in `rpcs3/Crypto/key_vault.h`, and the rounds
`rap_to_rif`.

Every sixteen bytes yield a klicensee. Only a protected file shows whether it is the right one, as the
book of `sony_core_edata` explains.
