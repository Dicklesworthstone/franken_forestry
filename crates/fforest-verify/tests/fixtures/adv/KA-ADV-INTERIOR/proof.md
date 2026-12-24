# KA-ADV-INTERIOR Reviewed Proof (§14.4 / §15.4, FS-14A)

- Quadratic foil `f(x) = (x - 1/2)^2 - 1/10` on `[0, 1]` has `f(0) = f(1) = 3/20 > 0` and interior minimum `f(1/2) = -1/10 < 0`.
- Endpoint-only sign certification falsely certifies positivity and must be refused as `Indeterminate` without a full-domain enclosure proof.
- Companion ADR-REG-03 KATs on `[0, 1]^2`: `3 - 2u - 2v` attains `-1 < 0` (fails); `1 + u/2 - v/2` has exact hull `[1/2, 3/2]` (passes).
- Independent reviewer: `adv-reviewer-independent`.
