Build Tools
===========

This directory contains input files for various build tools required for building Rhai.

| File           | Build tool  | Description                                                        |
| -------------- | :---------: | ------------------------------------------------------------------ |
| `keywords.txt` | GNU `gperf` | Input file for the tokenizer &ndash; keywords recognition.         |
| `reserved.txt` | GNU `gperf` | Input file for the tokenizer &ndash; reserved symbols recognition. |

The former Windows scoped runner was environment-specific verification
infrastructure. Its exact originals and hashes are described in
[the infrastructure handoff](../docs/development/infrastructure-separation.md).
It is not needed for a Cargo build or test run.
