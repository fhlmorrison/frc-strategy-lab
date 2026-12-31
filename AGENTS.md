# FRC Strategy Lab

Help an FRC team decide what to build, what to leave out, and what to prototype first. The project combines a Rust match engine, a Python study runner and a local replay dashboard. Work from the repository root.

## Robot architecture and CAD

When asked to turn a simulation robot into a design, model or render, follow [the concept workflow](concepts/README.md). Run the profile brief, check manual constraints, author a matching recipe if missing, build and inspect the outputs, then deliver the annotated sheet, CAD files and assumptions. Preserve existing concepts.

## When a new manual arrives

Read [the game implementation guide](kickoff/IMPLEMENTATION.md) and [the kickoff field guide](kickoff/README.md). Treat the supplied revision and applicable official updates as the source of game rules. The practice files are fictional. No 2027 rules are assumed here.

When asked to ingest a season, own the full workflow. Read the manual and diagrams, audit the extraction, implement missing mechanics, write tests, run matches, inspect replays and deliver a budget-aware report. Continue past a partial import. Use an explicit assumption or run alternative interpretations where possible. Flag unresolved rules that could change the decision.

- Record page, rule or table references separately from team estimates and modeling shortcuts. Keep the original draft and use a new path for reviewed work.
- Preserve `# UNREVIEWED` until the season has been checked against the manual. Never remove it just to enable a report.
- Keep the generic engine reusable. Put novel season state behind an explicit season directive. Preserve existing season behavior, CLI formats and saved replay compatibility.
- Keep public repository contents focused on source, small fixtures and selected reports. Leave local manuals, credentials, caches, raw replays and scratch runs out of commits.

## Modeling conventions

- Simulate square robots and movement at 20 Hz. Use meters, seconds and radians internally. Check units at the season-file boundary.
- Model acquisition, possession, movement, alignment and time spent scoring. Roll misses from robot quality and action probability. Omit projectile flight unless it changes a decision the study needs to answer.
- Distinguish hardware capabilities from driver policy. Compare whole feasible builds under the team's remaining hours, cost, mass and packaging constraints. Label any fallback budgets and performance estimates.
- Keep paired lineups, stations and seeds across alternatives. Preserve deterministic results across worker counts. A close replay illustrates a match. Use batch statistics to support recommendations.
- Freeze preseason predictions before inspecting current-season outcomes for validation. Preserve the original result when calibrating. Separate observed competition data, simulated effects and untested hypotheses.

## Verification

After engine or study changes, run the applicable checks. The Python integration tests use the release binary, so rebuild it first.

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo build --release
cargo test
python3 -m unittest discover -s tests
sha256sum -c validation26/frozen.sha256
```

The checksum command checks historical files only. Exercise changed behavior directly with new rule tests and a seeded replay. For dashboard changes run `python3 ui.py`, open the local dashboard, and check the changed controls and an older batch.

Report the manual revision, assumptions, validation performed, trial counts, seeds, leading builds, uncertainty, strongest counterexample and next useful prototype. Link to the season, tests and report. State which checks remain incomplete.
