import subprocess
import tempfile
import unittest
from pathlib import Path

from sync import merge


class StableSync(unittest.TestCase):
    def test_merge_preserves_motion_and_stops_on_conflicts(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)

            def git(*args):
                return subprocess.check_output(
                    ["git", "-C", directory, *args], text=True
                ).strip()

            git("init", "-q", "-b", "stable")
            git("config", "user.name", "test")
            git("config", "user.email", "test@example.org")
            (root / "editor").write_text("original")
            git("add", ".")
            git("commit", "-qm", "base")
            git("switch", "-qc", "motion")
            for name in ["Cargo.toml", "Cargo.lock", "theme", "editor"]:
                (root / name).write_text("motion")
            git("add", ".")
            git("commit", "-qm", "custom")
            git("switch", "-q", "stable")
            (root / "fix").write_text("stable")
            git("add", ".")
            git("commit", "-qm", "fix")
            git("switch", "-q", "motion")
            before = git("rev-parse", "motion")
            merge(root, "stable")
            self.assertEqual(git("rev-parse", "motion"), before)
            self.assertEqual((root / "fix").read_text(), "stable")
            for name in ["Cargo.toml", "Cargo.lock", "theme", "editor"]:
                self.assertEqual((root / name).read_text(), "motion")

            git("switch", "-q", "stable")
            (root / "editor").write_text("incompatible")
            git("commit", "-qam", "conflict")
            git("switch", "-q", "motion")
            with self.assertRaises(subprocess.CalledProcessError):
                merge(root, "stable")
            self.assertEqual(git("rev-parse", "motion"), before)
            self.assertEqual(git("status", "--porcelain"), "")


if __name__ == "__main__":
    unittest.main()
