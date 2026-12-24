# KA-ADV-STALE Reviewed Proof (§12.3–§12.6, M10, BD-062 / BD-651)

- Locking the mutable head file inode allows a second writer to lock a newly renamed head file concurrently (admits two publishers).
- Locking a stable `writer.lock` inode combined with `(epoch, seq, digest)` expected-head fencing allows only the fenced owner to publish.
- Stale writers before/after lock acquisition or epoch takeover and losing racing-genesis contenders refuse `FFOREST-REF-238` (`WriterFenced`, exit 6) with the committed head unchanged.
- Independent reviewer: `adv-reviewer-independent`.
