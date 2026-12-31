# Security policy

## Supported versions

PinDB is pre-alpha. Security fixes land on the `main` branch only; earlier pre-alpha tags, starting with
`v0.1.0-pre-alpha.1`, do not get separate fixes.

## Reporting a vulnerability

Report it privately through the repository's **Security** tab ("Report a vulnerability"), which opens a private
advisory that only the maintainers can see. Please do not open a public issue, pull request or discussion for it,
and do not include working exploit details in any public place.

A useful report says:

- which revision you tested (`git rev-parse HEAD`) and on which operating system;
- what an attacker controls: a database or log file, a SQL statement, parameters, or the API calls;
- what happens: a crash, a hang, unbounded memory or disk use, wrong results, data loss or corruption, or
  undefined behaviour;
- the smallest input or program that shows it.

This is a pre-alpha project maintained by a small team, so there is no guaranteed response time. Reports are
acknowledged and fixed as quickly as the maintainers can, and the reporter is credited unless they ask otherwise.

## Scope

In scope: anything in this repository that a crafted database or log file, SQL text or parameter values can use to
crash a program that uses PinDB, make it hang or exhaust memory or disk, read or change data it should not, or
silently corrupt or lose committed data.

Known gaps are listed in [docs/LIMITATIONS.md](docs/LIMITATIONS.md); for example, physical power-loss durability
has not been qualified yet. A report that shows one of them causes harm beyond what that page says is still welcome.
