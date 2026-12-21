# akatsuki-pp-rs

`akatsuki-pp-rs` is a fork of [rosu-pp](https://github.com/MaxOhn/rosu-pp) with customized calculations for relax and autopilot.

## Branches

Akatsuki's performance-service uses two branches of this repository, each pinned to a commit under its own crate name:

| Branch | Crate in performance-service | Calculates |
|---|---|---|
| `main` | `akatsuki-pp-rs` (package `akatsuki-pp`) | Relax and autopilot: relax osu!standard with the `osu_2019` module, relax taiko/catch and autopilot with this fork's rosu-pp code |
| `vanilla` | `vanilla-pp` (package `rosu-pp`) | Plays without relax or autopilot, in every mode: upstream rosu-pp kept bit-identical with osu!'s live pp |

`vanilla` follows upstream rosu-pp. Its `AGENTS.md` describes how its results are checked against osu!'s own calculator. The other branches hold pp reworks, which performance-service pins separately.

