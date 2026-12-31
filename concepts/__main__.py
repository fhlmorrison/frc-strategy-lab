"""Generate a simulation brief or build a reviewed SolidCraft concept."""
import argparse
import base64
import importlib
import json
import os
from pathlib import Path
import subprocess
import tempfile
from xml.sax.saxutils import escape


def brief(game, robot, expected=None):
    text = game.read_text()
    rows = [line.partition("#")[0].split() for line in text.splitlines()]
    selected = [r for r in rows if len(r) > 1 and r[1] == robot]
    profiles = [r for r in selected if r[0] == "robot"]
    if len(profiles) != 1 or len(profiles[0]) != 5:
        names = ", ".join(r[1] for r in rows if r and r[0] == "robot")
        raise ValueError(f"Expected one robot row for {robot}. Available profiles include {names}")
    if "# UNREVIEWED" in text:
        raise ValueError("Season is marked UNREVIEWED. Review the manual before designing.")
    lines = [f"# {robot} | {game.stem}", "", f"Simulation inputs from `{game}`. These are estimates.", ""]
    used = set()
    for title, sequence in zip(("Autonomous", "Teleop priority", "Finish"), profiles[0][2:]):
        actions = []
        for step in sequence.split(","):
            if step == "-":
                continue
            name, seconds, *prob = step.split(":")
            used.add(name)
            chance = f", {float(prob[0]):.0%} step probability" if prob else ""
            actions.append(f"{name} ({seconds} s{chance})")
        lines.append(f"- **{title}** " + (" → ".join(actions) or "None"))
    if expected is not None and used != expected:
        raise ValueError(f"Review the CAD recipe for changed actions {sorted(used ^ expected)}")
    for row in selected:
        if row[0] == "drive":
            lines.append(f"- **Drive** {row[4]} m/s maximum, {row[5]} m/s² acceleration")
        if row[0] == "quality":
            lines.append(f"- **Scoring quality** {float(row[2]):.1%}")
        if row[0] == "flow":
            lines.append(f"- **Fuel** {row[2]} gross capacity, {row[3]}/s intake, {row[4]}/s shooter")
    for row in rows:
        if row[:3] == ["overlap", "robot", robot]:
            lines.append(f"- **Concurrent shooting** {row[3]} m radius, {row[4]} m/s speed limit, "
                         f"{float(row[5]):.0%} relative loss at that speed")
    if any(r and r[0] == "strategy" for r in rows):
        lines.extend(["", "Fuel step labels are script inputs. Flow rates and handling delays determine throughput."])
    lines.extend(["", "Step times exclude travel and pickup. Driver policy does not specify hardware."])
    return "\n".join(lines)


def verify(report, recipe):
    bounds = report["total"]["bbox"]
    size = tuple(round(b-a, 3) for a, b in zip(bounds["min"], bounds["max"]))
    if report["body_count"] != recipe.BODY_COUNT or report["total"]["open_bodies_skipped"]:
        raise ValueError(f"Expected {recipe.BODY_COUNT} closed bodies, got {report['body_count']} bodies")
    if size != recipe.SIZE or abs(bounds["min"][2]) > 0.01:
        raise ValueError(f"Expected {recipe.SIZE} mm on the floor, measured {bounds}")
    rails = [b["bbox"] for b in report["bodies"] if b["name"].startswith("Rail")]
    if not rails:
        raise ValueError("Missing Rail bodies for frame measurement")
    frame = tuple(round(max(r["max"][i] for r in rails) - min(r["min"][i] for r in rails), 3)
                  for i in (0, 1))
    if frame != recipe.FRAME:
        raise ValueError(f"Expected frame {recipe.FRAME} mm, measured {frame}")
    return size


def sheet(recipe, image, size):
    encoded = base64.b64encode(image.read_bytes()).decode()
    svg = ['<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" '
           'width="1800" height="1200" font-family="FreeSans, sans-serif">',
           '<rect width="1800" height="1200" fill="#f4f7fa"/>',
           '<ellipse cx="600" cy="918" rx="410" ry="98" fill="#dfe7ee"/>',
           f'<image x="-60" y="-148" width="1320" height="1200" xlink:href="data:image/png;base64,{encoded}"/>']

    def label(x, y, text, font=26, color="#152c42", weight=400):
        svg.append(f'<text x="{x}" y="{y}" font-size="{font}" fill="{color}" '
                   f'font-weight="{weight}">{escape(text)}</text>')

    label(64, 66, "FRC   /   " + recipe.TITLE, 22, "#007c80", 700)
    label(60, 150, recipe.ROBOT, 86, "#152c42", 700)
    label(64, 196, recipe.SUBTITLE, 28)
    for i, (x, y, title, first, second) in enumerate(recipe.NOTES):
        top = 144 + i * 182
        for cx, cy in [(x, y), (1150, top-10)]:
            svg.append(f'<circle cx="{cx}" cy="{cy}" r="24" fill="#12344b" stroke="white" stroke-width="3"/>')
            label(cx-8, cy+9, str(i+1), 26, "white", 700)
        label(1195, top, title, 33, "#13304a", 700)
        label(1195, top+45, first)
        label(1195, top+80, second)
    svg.append('<rect y="1060" width="1800" height="140" fill="#132f46"/>')
    stats = [("FRAME", " × ".join(f"{v:g}" for v in recipe.FRAME)+" mm"),
             ("WITH BUMPERS", f"{size[0]:g} × {size[1]:g} mm"),
             ("STOWED HEIGHT", f"{size[2]:g} mm"), ("DESIGN STATUS", "Packaging concept")]
    for i, (name, value) in enumerate(stats):
        label(64+425*i, 1110, name, 20, "#78ded6", 700)
        label(64+425*i, 1160, value, 34, "white", 700)
    return "".join(svg) + "</svg>"


def build(name, out):
    if out.exists():
        raise ValueError(f"{out} already exists. Choose a fresh --out directory.")
    if not name.isidentifier() or name.startswith("_") or not Path(f"concepts/{name}.py").is_file():
        raise ValueError("Unknown recipe. See concepts/README.md to add a design.")
    recipe = importlib.import_module(f"concepts.{name}")
    if len(recipe.NOTES) > 5:
        raise ValueError("The architecture sheet supports at most five callouts.")
    description = brief(Path(recipe.GAME), recipe.ROBOT, recipe.ACTIONS)
    notes = Path(recipe.__file__).with_suffix(".md").read_text()
    out.parent.mkdir(parents=True, exist_ok=True)
    cli = os.environ.get("SOLIDCRAFT_CLI", "solidcraft-cli")
    env = dict(os.environ, APPIMAGE_EXTRACT_AND_RUN="1")
    with tempfile.TemporaryDirectory(dir=out.parent) as tmp:
        work = Path(tmp)
        script = json.dumps({"commands": recipe.commands()})
        subprocess.run([cli, "run", "-", "--save", "Robot.sc", "--out", "Robot.step",
                        "--json-out", "measure.json", "--quiet"], input=script,
                       text=True, cwd=work, env=env, check=True)
        size = verify(json.loads((work/"measure.json").read_text()), recipe)
        (work/"measure.json").unlink()
        subprocess.run([cli, "render", "Robot.sc", "--width", "1650", "--height", "1500",
                        "--transparent", "--out", "Render.png"], cwd=work, env=env,
                       stdout=subprocess.DEVNULL, check=True)
        subprocess.run(["rsvg-convert", "-o", str(work/"Architecture.png")], check=True,
                       input=sheet(recipe, work/"Render.png", size).encode())
        (work/"README.md").write_text(description + "\n\n"
            "[Sheet](Architecture.png) · [Render](Render.png) · [CAD](Robot.sc) · [STEP](Robot.step)\n\n"
            f"Measured {recipe.BODY_COUNT} bodies, {' × '.join(f'{v:g}' for v in size)} mm stowed.\n\n" + notes)
        work.rename(out)
    print(out/"README.md")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    profile = commands.add_parser("brief")
    profile.add_argument("game", type=Path)
    profile.add_argument("robot")
    generate = commands.add_parser("build")
    generate.add_argument("recipe")
    generate.add_argument("--out", type=Path)
    args = parser.parse_args()
    try:
        if args.command == "brief":
            print(brief(args.game, args.robot))
        else:
            build(args.recipe, args.out or Path("runs/concepts")/args.recipe)
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
