"""Prepare a detached candidate; only CI's promotion job can advance motion."""

import json
import os
import re
import subprocess
import tomllib
from pathlib import Path


def git(root, *args):
    return subprocess.check_output(["git", "-C", root, *args], text=True).strip()


def merge(root, stable):
    git(root, "switch", "--detach")
    try:
        subprocess.run(["git", "-C", root, "merge", "--no-ff", "--no-commit", stable],
                       check=True)
        if (root / ".git/MERGE_HEAD").exists():
            # Upstream CI has its own deployment credentials and release triggers.
            if (root / ".github/workflows").exists():
                git(root, "restore", "--source=HEAD", "--staged", "--worktree", ".github/workflows")
            git(root, "commit", "-m", "Merge stable Zed into Motion")
    except subprocess.CalledProcessError:
        if (root / ".git/MERGE_HEAD").exists():
            git(root, "merge", "--abort")
        raise


def prepare(root):
    stable = os.environ["STABLE"]
    if not re.fullmatch(r"v\d+\.\d+\.\d+", stable):
        raise ValueError("Expected a Zed stable release")
    base = git(root, "rev-parse", "HEAD")
    git(root, "fetch", "--no-tags", "https://github.com/zed-industries/zed.git",
        f"refs/tags/{stable}")
    upstream = git(root, "rev-parse", "FETCH_HEAD^{commit}")
    previous = git(root, "rev-parse", "origin/zed-stable")
    if git(root, "merge-base", previous, base) != previous:
        raise ValueError("motion is missing the previous stable merge")
    if upstream == previous and os.environ["GITHUB_EVENT_NAME"] == "schedule":
        print("Already on", stable)
        return
    merge(root, upstream)
    if (root / "crates/zed/RELEASE_CHANNEL").read_text().strip() != "stable":
        raise ValueError("Unexpected release channel")
    zed = tomllib.loads((root / "crates/zed/Cargo.toml").read_text())["package"]["version"]
    if stable != f"v{zed}":
        raise ValueError("Zed version mismatch")
    motion = json.loads((root / "motion/version.json").read_text())["version"]
    if not re.fullmatch(r"\d+\.\d+\.\d+", motion):
        raise ValueError("Invalid Motion version")
    ref = os.environ["GITHUB_REF"]
    if ref.startswith("refs/tags/") and ref != f"refs/tags/motion-v{motion}":
        raise ValueError("Tag does not match motion/version.json")
    if git(root, "rev-parse", "HEAD") != base:
        # A bundle carries both parents and the exact tree tested on Windows.
        git(root, "branch", "candidate", "HEAD")
        git(root, "bundle", "create", "candidate.bundle", "candidate", f"^{base}")
    with open(os.environ["GITHUB_OUTPUT"], "a") as output:
        for key, value in dict(candidate=git(root, "rev-parse", "HEAD"),
                               upstream=upstream, previous=previous, motion=motion,
                               zed=zed).items():
            print(f"{key}={value}", file=output)


if __name__ == "__main__":
    prepare(Path.cwd())
