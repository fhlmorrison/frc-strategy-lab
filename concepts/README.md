# Robot concepts from simulation profiles

Ask Codex to “build a robot concept for High in games/2025.game” or start with a profile brief from the repository root.

```sh
python3 -m concepts brief games/2025.game Flex
```

The brief uses Python alone and reads explicit profile rows including flow and concurrent shooting settings. For a synthesized study winner, first export the actual build as a named profile in a scratch season. A profile describes actions, timing and driver priorities. It does not contain a mechanical design.

The build uses SolidCraft CLI (tested on 0.78.0, override with an absolute `SOLIDCRAFT_CLI` path) and `rsvg-convert` from librsvg. FreeSans is recommended. The CLI runs the same command batches as SolidCraft MCP without attaching to an open design. Linux AppImages run in extraction mode so FUSE is optional.

Recipes, design notes and CAD exports stay local. The repository ships the runner without example designs. Output goes to a fresh directory under `runs/concepts/`. Open `README.md` there for the brief, manual checks, editable model, STEP file, transparent render and architecture sheet. Existing directories are preserved.

## Adding a design with Codex

1. Run the brief. Read the season file and the applicable manual, diagrams and updates. Cite the revision and rules in `concepts/<name>.md`. Identify scoring and pickup geometry, starting envelope, expansion, weight, bumper and endgame constraints. Record uncertainty when a source is missing. Never carry one season’s limits into another.
2. Choose one plausible mechanism per required function. Separate simulation targets, sourced dimensions and design assumptions. Explain the tradeoff, strongest failure case and first physical test. Keep notes self-contained so they travel with the exports.
3. Create a trusted Python recipe at `concepts/<name>.py` alongside the notes. The runner imports this file as Python code. Set the game, profile, action set, dimensions in mm, expected body count, titles and up to five callouts. Return SolidCraft commands from `commands()`. Use Z up, floor at zero and front toward negative Y. Name perimeter frame members with the prefix `Rail`. Use SolidCraft MCP for interactive geometry checks when available. Consult `solidcraft-cli skill solidcraft-modeling reference.md` for command shapes.
4. Run `python3 -m concepts build <name>` using the recipe name without the extension. Use `--out runs/concepts/<name>-v2` for a new revision. The runner checks action names, body count, open bodies, frame spans, floor and overall extents. Review changed timing and rules separately. Inspect both images and adjust marker positions in the 1800 × 1200 sheet. Check piece clearances and swept volumes separately. A static bounding box cannot certify legality, mass, stability or reach.
5. Deliver the sheet, editable CAD, STEP, render and notes. Keep scratch exports and manuals out of commits. Run `python3 -m unittest discover -s tests -p test_concepts.py` and rebuild the changed recipe.

## Local recipe interface

Use a Python identifier beginning with a letter for the filename stem. Define these module attributes.

| Attribute | Value |
|---|---|
| `GAME`, `ROBOT` | Repository-relative season path and exact robot name |
| `ACTIONS` | Set of action names used across all three phases, excluding the empty marker `-` |
| `FRAME`, `SIZE` | Tuples of frame X/Y spans and overall stowed X/Y/Z spans, in mm to three decimal places |
| `BODY_COUNT` | Expected closed body count after all operations |
| `TITLE`, `SUBTITLE` | Season heading and short architecture description |
| `NOTES` | Up to five tuples of marker x, marker y, title and two short lines of text. Coordinates start at the top left of the sheet |
| `commands()` | Function returning a list of SolidCraft command dictionaries, each with a `command` name and `params` dictionary |

The sheet places the 1650 × 1500 transparent render at 80% scale with its top-left corner at (−60, −148). Use the resulting sheet coordinates for markers. Recheck the labels after geometry or camera changes.
