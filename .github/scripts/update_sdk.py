"""Resolve only published Lightweight builds, with immutable Git and Cargo pins."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tomllib

SDK = "T3-project/pleiadesUIKit"
URL = f"https://github.com/{SDK}.git"
CRATE = "pleiades-lightweight"
SEMVER = r"(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)\.(?:0|[1-9][0-9]*)"


def require(ok, reason):
    if not ok:
        raise ValueError(reason)


def api(path, *flags):
    return json.loads(subprocess.check_output(["gh", "api", f"repos/{SDK}/{path}", *flags]))


def version(s):
    require(re.fullmatch(SEMVER, s), "Invalid SDK version")
    return tuple(map(int, s.split(".")))


def latest():
    releases = [r for page in api("releases?per_page=100", "--paginate", "--slurp")
                for r in page if not r["draft"] and not r["prerelease"]
                and re.fullmatch("lightweight-v" + SEMVER, r["tag_name"])]
    if not releases:
        return None
    release = max(releases, key=lambda r: version(r["tag_name"].removeprefix("lightweight-v")))
    tag = release["tag_name"]
    target = tag.removeprefix("lightweight-v")
    require(release["author"]["login"] == "github-actions[bot]", "Unexpected publisher")
    ref = api("git/ref/tags/" + tag)["object"]
    sha = ref["sha"]
    require(ref["type"] == "commit" and re.fullmatch("[a-f0-9]{40}", sha), "Invalid tag")
    require(release["body"].splitlines()[:2] == [f"SDK commit {sha}", f"Version {target}"],
            "Release metadata differs from tag")
    source = release["target_commitish"]
    require(re.fullmatch("[a-f0-9]{40}", source), "Invalid release source")
    runs = api("actions/workflows/lightweight.yml/runs?branch=main&event=push&head_sha=" + source)
    require(any(r["head_sha"] == source and r["conclusion"] == "success"
                and r["path"] == ".github/workflows/lightweight.yml"
                and r["head_repository"]["full_name"] == SDK for r in runs["workflow_runs"]),
            "Missing successful Lightweight build")
    if source != sha:
        commit = api("commits/" + sha)
        require([p["sha"] for p in commit["parents"]] == [source]
                and [f["filename"] for f in commit["files"]] == [f"crates/{CRATE}/Cargo.toml"],
                "Unexpected release changes")
    return target, sha


def pins():
    manifest = tomllib.loads(Path("Cargo.toml").read_text())["build-dependencies"][CRATE]
    rev = manifest["rev"]
    require(manifest["git"] == URL and re.fullmatch("[0-9a-f]{40}", rev), "Invalid SDK pin")
    package, = (p for p in tomllib.loads(Path("Cargo.lock").read_text())["package"]
                if p["name"] == CRATE)
    require(package["source"] == f"git+{URL}?rev={rev}#{rev}"
            and manifest["version"] == "=" + package["version"], "Inconsistent lock")
    return package["version"], rev


def main():
    new = latest()
    old, sha = pins()
    if sys.argv[1:] == ["verify"]:
        require(new == (old, sha), "SDK was superseded")
        return
    if not new or new == (old, sha):
        print("No Lightweight update")
        return
    target, rev = new
    require(version(target) > version(old) or
            (old == target == "0.1.0" and sha == "64a03115e0e007a168228b7e24aa44dab79fb503"),
            "Refusing a downgrade or moved tag")
    path = Path("Cargo.toml")
    line = next(s for s in path.read_text().splitlines() if s.startswith(CRATE + " = "))
    updated = line.replace("=" + old, "=" + target).replace(sha, rev)
    path.write_text(path.read_text().replace(line, updated))
    subprocess.run(["cargo", "metadata", "--format-version", "1",
                    "--filter-platform", "x86_64-unknown-linux-gnu"], stdout=subprocess.DEVNULL, check=True)
    require(pins() == new, "Unexpected Cargo resolution")
    with open(os.environ["GITHUB_OUTPUT"], "a") as out:
        print("version=" + target, file=out)


if __name__ == "__main__":
    main()
