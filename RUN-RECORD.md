# Run record — xrpl-escrow-preflight

Re-run 2026-12-18 (quiet climb 2026-12-18-1453) on the Muse VM,
rustc edition 2021, `-Dwarnings` on every build. Raw outputs below.

## Tests (embedded suite, run through the binary's `--test` shape)

```
rustc --edition=2021 -Dwarnings -O xrpl-escrow-preflight.rs -o xrpl-escrow-preflight
./xrpl-escrow-preflight --test
xrpl-escrow-preflight: all tests passed (8/8 table, token rows, warning, epoch)
```

Exit 0. The suite covers all five documented EscrowCreate combination
rows plus the token-row refusals, the no-finish-window warning, and
the Ripple Epoch conversions (epoch 0 → 2000-01-01T00:00:00Z;
1479856358 → 2016-11-22T23:12:38Z).

Matches the saved run in `expand-range-2026-12-17/TEST-RECORD.md`.
Sensitivity: this tool checks the documented combination table only;
server-side token checks (Allow Trust Line Locking, MPT Can Escrow +
Can Transfer, authorization) are named in the output as unchecked and
no server-acceptance claim is made — stated in the README.

## Live-reference re-verification — 2026-12-18 (swarm wave 3)

The EscrowCreate reference was re-read firsthand today from the
xrpl-dev-portal master source (the page behind xrpl.org). Its
combination table still lists exactly the five encoded rows, with the
same two rows marked "XRP only" (Time-based; Timed conditional), and
still states that a conditional escrow with no expiration cannot be
created. The token notes on the page (Allow Trust Line Locking; MPT
Can Escrow + Can Transfer; both sides pre-authorized for authorized
tokens) and the error codes the tool names as server-side
(tecNO_PERMISSION, tecNO_AUTH, tecUNFUNDED, tecFROZEN) all match the
tool's text.

On top of the embedded suite, a CLI-level pass ran 63 checks against
the compiled binary, 0 mismatches:

- all 8 field-presence combinations × {XRP, token} amounts (16 runs):
  verdicts match the published table, including the token refusals on
  the two XRP-only rows and the server-side note on token rows that
  stay in the table;
- the no-finish-window warning boundary: fires at CancelAfter ==
  FinishAfter and below, silent at FinishAfter + 1;
- the reference page's own example vector (FinishAfter 533171558,
  CancelAfter 533257958, with a Condition) returns "Timed conditional
  with expiration", IN TABLE;
- Ripple Epoch conversion cross-checked against an independent
  implementation (Python datetime) on 43 values (0, both example
  values, and 40 seeded random values up to 2,000,000,000): all agree
  to the second.

What this proves: the encoded table, the token-row behaviour, the
warning boundary and the epoch rendering all match the currently
published reference, verified today at the CLI surface rather than
only in the embedded tests. What it still does not prove: server
acceptance of any escrow — balance, flags, authorization and freeze
state remain server-side and are named as unchecked in the output,
by design.
