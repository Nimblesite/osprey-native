"""Exercise the production host callbacks with its entry-scoped store and a desktop event loop."""
import argparse
import json
import os
import subprocess
import tempfile
import tomllib
from pathlib import Path


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--memory", choices=["gc", "arc"], default="arc")
    parser.add_argument("--coverage-json", type=Path)
    args = parser.parse_args()
    suite = Path(__file__).resolve().parent
    host = suite.parents[1] / "capi"
    manifest = (host / "osprey.toml").read_text()
    roots = tomllib.loads(manifest)["project"]["source_roots"]
    with tempfile.TemporaryDirectory() as temp:
        stage = Path(temp)
        # Osprey permits mutable state and executable test declarations only in the entry file.
        entry = (host / "host.ospml").read_text()
        staged_entry = stage / "host.ospml"
        staged_entry.write_text(entry.replace("\nmain () =", "\nrunHost () =")
                                + (suite / "journey.ospml.inc").read_text())
        subprocess.run([os.environ.get("CC", "cc"), "-std=c11", "-Wall", "-Wextra", "-Werror",
                        "-c", suite / "interact.c", "-o", stage / "interact.o"], check=True)
        subprocess.run(["ar", "rcs", stage / "libjourney.a", stage / "interact.o"], check=True)
        env = os.environ.copy()
        env["LIBRARY_PATH"] = os.pathsep.join([temp, env.get("LIBRARY_PATH", "")])
        for root in roots:
            if root != ".":
                manifest = manifest.replace(f'"{root}"', f'"{(host / root).resolve()}"')
        for source in host.glob("*.ospml"):
            if source.name != "host.ospml":
                (stage / source.name).symlink_to(source)
        (stage / "osprey.toml").write_text(manifest)
        command = ["bash", str(suite.parents[5] / "scripts/suite.sh"), env.get("OSPREY_BIN", "osprey"), temp, f"--memory={args.memory}"]
        report = stage / "window.json"
        if args.coverage_json:
            command.extend(["--coverage-json", str(report)])
        subprocess.run(command, check=True, timeout=120, env=env)
        if args.coverage_json:
            # Map the entry prefix back to its identical production line numbers. The appended
            # journey is a test file and has a separate origin after that prefix.
            files = {}
            for name, source in json.loads(report.read_text())["files"].items():
                path = Path(name).resolve()
                if path == staged_entry.resolve():
                    source = {"lines": {line: hits for line, hits in source["lines"].items()
                                        if int(line) <= len(entry.splitlines())}}
                    path = host / "host.ospml"
                files[str(path)] = source
            args.coverage_json.write_text(json.dumps({"files": files}))


if __name__ == "__main__":
    main()
