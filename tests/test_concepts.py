import tempfile
import unittest
from pathlib import Path

from types import SimpleNamespace
from concepts.__main__ import brief, build, verify


class ConceptTests(unittest.TestCase):
    def test_profile_order_and_probabilities(self):
        result = brief(Path("games/2025.game"), "Flex")
        self.assertIn("L4 (4 s) → processor (3 s)", result)
        self.assertIn("deep (13 s, 88% step probability)", result)
        self.assertIn("89.0%", result)
        self.assertIn("T3", brief(Path("games/2026.game"), "P10"))

    def test_mismatched_actions(self):
        with self.assertRaisesRegex(ValueError, "changed actions"):
            brief(Path("games/2025.game"), "High", {"leave"})

    def test_preserve_output(self):
        with tempfile.TemporaryDirectory() as directory:
            with self.assertRaisesRegex(ValueError, "already exists"):
                build("local_design", Path(directory))

    def test_unreviewed(self):
        with tempfile.TemporaryDirectory() as directory:
            game = Path(directory)/"draft.game"
            game.write_text("# UNREVIEWED\nrobot Demo leave:1 L1:2 park:1\n")
            with self.assertRaisesRegex(ValueError, "UNREVIEWED"):
                brief(game, "Demo")

    def test_geometry_checks(self):
        recipe = SimpleNamespace(BODY_COUNT=1, FRAME=(736.6, 736.6), SIZE=(920, 920, 1044))
        bounds = {"min": [-460, -460, 0], "max": [460, 460, 1044]}
        rail = {"min": [-368.3, -368.3, 69], "max": [368.3, 368.3, 119]}
        report = {"total": {"bbox": bounds, "open_bodies_skipped": 0}, "body_count": 1,
                  "bodies": [{"name": "Rail1", "bbox": rail}]}
        self.assertEqual(verify(report, recipe), recipe.SIZE)
        rail["max"][0] += 1
        with self.assertRaisesRegex(ValueError, "frame"):
            verify(report, recipe)
        bounds["max"][2] += 1
        with self.assertRaisesRegex(ValueError, "floor"):
            verify(report, recipe)

    def test_flow_brief(self):
        with tempfile.TemporaryDirectory() as directory:
            game = Path(directory)/"flow.game"
            game.write_text(Path("games/2026-strategy.game").read_text() +
                            "\noverlap robot P10 3.6 1.5 0.2\n")
            result = brief(game, "P10")
            self.assertIn("55 gross capacity", result)
            self.assertIn("20% relative loss", result)

    def test_missing_recipe(self):
        with tempfile.TemporaryDirectory() as directory:
            output = Path(directory)/"new"
            with self.assertRaisesRegex(ValueError, "Unknown recipe"):
                build("../invalid", output)
            self.assertFalse(output.exists())
