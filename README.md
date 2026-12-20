# xrpl-escrow-preflight

A runnable checker for the XRPL EscrowCreate condition / finish / cancel
field-combination table published in the EscrowCreate reference.

It encodes all five documented combination rows, refuses a token amount on an
"XRP only" row, renders FinishAfter/CancelAfter from Ripple Epoch seconds to
UTC, and warns when CancelAfter leaves no finish window. Server-side token
checks (Allow Trust Line Locking, MPT Can Escrow + Can Transfer,
authorization) are named in the output as unchecked — this tool checks the
combination table only and makes no server-acceptance claim.

## Build and run

```sh
rustc --edition=2021 -Dwarnings -O xrpl-escrow-preflight.rs -o xrpl-escrow-preflight
./xrpl-escrow-preflight --test   # when built with --test
```

Single file, Rust standard library only, no network access.

## Licence

MIT — see `LICENSE` in this folder.
