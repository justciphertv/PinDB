# Qualification of 703a85b (Phase 13.6A) and bfae131

Linux, boxd VM `pindb-linux` (Ubuntu 24.04, 4 vCPU, 16 GiB, rustc 1.98.1), commit 703a85b:
fmt and clippy clean; tests 653 passed / 0 failed in default, all-features and
windows-direct-journal configurations; 6 doctests. Checkpoint, crash-matrix and recovery tests
repeated 20 rounds (38 tests per round) with no failure. Fuzzing (`sql_exec` 900 s and all
targets 60 s) exited cleanly. `status.txt`, `log-tail.txt`.

Windows, clean worktree, gate script with the missing-temp-directory fix:
703a85b and bfae131 each 656 / 657 / 657 tests, 0 failed, 6 doctests, fmt and clippy clean
(`gate-*-windows.log`). Windows compiles three tests that Linux does not.

The first Windows gate run on 703a85b reported no test counts: its temp directory no longer
existed, so every test binary failed to link, and the old script hid that. The script now
creates the directory and prints TEST_FAIL when no test binary reports a result.
