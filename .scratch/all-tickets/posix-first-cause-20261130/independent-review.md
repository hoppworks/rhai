# Independent combined first-cause review — 2026-11-30

Standards: **PASS**. Spec: **PASS** for the named POSIX first-cause scenario.
No actionable blocking findings.

The reviewer checked the project/global rules, diff, fixture, proof, runner,
original Darwin and mirrored Linux statuses/logs, and three pinned source,
fixture and lock hashes. Each host showed two intentional post-readback RED
101 results and four GREEN 0 results in the exact base and combined profiles.
The assertions cover public cached results, exact captured bytes and EOF,
live child identity, reaping and Managed group absence. Darwin's command
readback supports the fixture-path claim; Linux additionally has exact raw
argv readback. The review was read-only and ran no test or build.

Acceptance is limited to the tested, gated sequence and named modes/profiles.
It does not establish ungated race coverage, other feature combinations,
Windows behavior or release closure.
