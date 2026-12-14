# pinfuzz corpus

Optional extra inputs for `pinfuzz`, one directory per target:

    corpus/<target>/<any-file>

Each file is loaded as a raw byte input and mutated alongside the built-in
seeds from `pincore::fuzzing::seeds`. Keep files small (pages are 8 KiB), and
add a file only when it reproduces an interesting decoder path. The directories
are created on demand. Nothing is required here, so the directories may be
empty.
