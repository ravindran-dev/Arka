#!/usr/bin/env python3
"""Read-only integration checks; never build, deploy or alter Git state."""
import argparse
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]


def git(*args, cwd=ROOT):
    return subprocess.check_output(["git", *args], cwd=cwd, text=True).strip()


def check(base=None):
    source = ROOT / "vendor/archon"
    expected = (ROOT / "integrations/archon/source-revision").read_text().strip()
    if len(expected) != 40 or any(c not in "0123456789abcdef" for c in expected):
        raise ValueError("source-revision must be a full commit SHA")
    if git("rev-parse", "HEAD", cwd=source) != expected:
        raise ValueError("Archon checkout differs from recorded revision")
    if git("status", "--porcelain", cwd=source):
        raise ValueError("Archon pinned source contains local changes")
    modules = git("config", "-f", ".gitmodules", "--get", "submodule.vendor/archon.url")
    if modules != "https://github.com/ravindran-dev/archon.git":
        raise ValueError("unexpected Archon source URL")
    # Keep existing distro command implementations outside this contribution.
    # Full SHA: CI fetches exactly this commit, since the submodule clone is shallow.
    upstream = "dbe9ceb778c93f746ef415454897ecdbc4a0acff"
    if subprocess.run(["git", "cat-file", "-e", f"{upstream}^{{commit}}"], cwd=source,
                      stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL).returncode:
        raise ValueError(f"upstream base {upstream} is not in vendor/archon; "
                         f"run: git -C vendor/archon fetch --depth=1 origin {upstream}")
    changed = git("diff", "--name-only", upstream, expected, cwd=source).splitlines()
    if any(p.startswith("crates/archon-distro/src/backend/") or p == "crates/archon-distro/src/backend.rs" for p in changed):
        raise ValueError("pin changes existing native backend implementations; separate review required")
    if base:
        changed = git("diff", "--name-only", base).splitlines()
        protected = ("kernel/", "firmware/", "arkad/", "containers/", "systemd/greenboot", "systemd/arka-bootc-status")
        if any(p.startswith(protected) for p in changed):
            raise ValueError("integration changes protected OS components; separate review required")
    print("Archon source pin and integration scope checks passed")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--base", help="base commit for OS scope review")
    args = parser.parse_args()
    try:
        check(args.base)
    except (ValueError, OSError, subprocess.CalledProcessError) as error:
        print(f"Archon integration check failed: {error}", file=sys.stderr)
        sys.exit(1)
