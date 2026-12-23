# ADR 0020. Plain open repairs an unacknowledged torn WAL tail

Status: accepted by the owner on Dec 22, 2026.

## Decision

`WalTree::open`, `Database::open` and therefore `RelationalDatabase::open` now cut off an incomplete final WAL
record, under exactly the rules `open_repairing_tail` already used: the generation header, every complete record
and the commit recorded by the journal must validate, the torn bytes must come after them, and the WAL is
truncated and synced before anything else is written. `open_repairing_tail` stays as the same call. The new
`WalTree::open_strict` and `Database::open_strict` keep the old refusal (`IncompleteTail`, no file changed).

## Why

On Linux a process killed during a commit can leave the start of a WAL record that was never acknowledged. The
commit worker writes each group with one `write` call, and the kernel can stop a buffered `write` between pages
when the process gets SIGKILL. `pinpower kill-cycles` hit this in roughly one cycle in fifteen on the cloud VM, on
both 4b77e11 and 937e1bf. In every case repair kept every acknowledged commit. Before this change a server killed
by the OOM killer or a container stop timeout would not start again with a plain open.

## Alternatives

- Keep strict open as the default and change only the harness: applications would still fail to restart after
  a kill unless they knew to call `open_repairing_tail`.
- Write each group so a kill cannot tear it: a buffered `write` larger than a page has no such guarantee, and
  the record format already tells a torn tail from damage.

## Consequences

- Opening after a kill may truncate the WAL file. Use `open_strict` to inspect such files without changing them.
- A cut inside a record the journal marked as committed, or damage inside a complete record, is still refused.
- `pinpower kill-cycles` accepts a repaired torn tail and reports `repaired_cycles`; any other strict-open failure
  still fails the run. See [PHYSICAL_DURABILITY_TESTING.md](../PHYSICAL_DURABILITY_TESTING.md).
