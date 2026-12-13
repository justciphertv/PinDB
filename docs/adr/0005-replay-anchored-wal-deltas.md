# ADR 0005. Anchor compact WAL records to complete pages

Accepted as an opt-in experiment. The full-image WAL remains the production format emitted by default. The experimental writer can encode a small, single-frame update against a validated full WAL after-image in the current replay suffix. Its anchor table is fixed in capacity and is reset at checkpoints and WAL generation switches. A compact record never supplies a base for another compact record.

Recovery validates the entire anchored stream before applying any page. A concrete full anchor is available in the log even when the underlying tree page is torn. A missing anchor or corrupt record fails validation. Checks on identity, transaction position, allocation and patch bounds remain mandatory.

This avoids depending on a checkpointed tree page that the writer can later overwrite in place. Logical records, arbitrary delta chains, and deferred dirty-page publication are separate design changes. The new record magic makes legacy readers reject compact logs explicitly. A current reader can recover the file and rotate to a clean full-format generation before downgrade. [Hybrid WAL architecture](../WAL_ARCHITECTURE.md)
