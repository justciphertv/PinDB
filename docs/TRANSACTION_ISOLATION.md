# Transaction isolation

The shared API implements stable committed snapshots and first-committer-wins validation of write intents. A transaction sees the published boundary at acquisition plus its own overlay if it can write. A conflicting key is reported before WAL append. The worker replays accepted logical changes on the latest tree, so disjoint updates to records in the same page cannot install stale page images.

| Behavior | Guarantee |
| --- | --- |
| Dirty reads | Private staged writes are invisible to other transactions. |
| Repeat point, range, insert and delete visibility | A transaction retains its original committed boundary. Its own writes overlay that boundary. |
| Same-key writes | A newer accepted write intent rejects a stale writer. Updating a key away and back still conflicts. |
| Multi-key and grouped publication | A new snapshot sees the whole published group or the preceding boundary. Intermediate group sequences are durable ordering markers and cannot be opened as snapshots. |
| Phantoms within a snapshot | Concurrent inserts and deletes cannot change a repeated range in that snapshot. |
| Write skew and predicate anomalies | Allowed across disjoint write sets. Reads and ranges are not validated at commit. |

Conflict detection is conservative for write intents. A transaction that changes any page can record an intent for an identical update in the same transaction. Same-key intents in an assembling group can conflict before no-op elimination. A standalone identical write emits no WAL and leaves no committed conflict entry. These choices can cause extra aborts without allowing two conflicting changed writes to commit from the same stale view.

The manager serializes physical writing and publication. Independent callers can prepare logical overlays simultaneously. This provides snapshot isolation over the key-value interface. There is no separate read-committed or serializable mode, constraint scheduler, predicate lock, or SQL engine.

[Transaction API](TRANSACTION_API.md) · [Isolation decision](adr/0007-snapshot-isolation-and-conflicts.md)
