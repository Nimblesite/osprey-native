"""Exercise the production host callbacks with its entry-scoped store and a desktop event loop."""
import os
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path


def main():
    suite = Path(__file__).resolve().parent
    host = suite.parents[1] / "capi"
    manifest = (host / "osprey.toml").read_text()
    roots = tomllib.loads(manifest)["project"]["source_roots"]
    with tempfile.TemporaryDirectory() as temp:
        stage = Path(temp)
        # Osprey permits mutable state and executable test declarations only in the entry file.
        (stage / "host.ospml").write_text(
            (host / "host.ospml").read_text().replace("\nmain () =", "\nrunHost () =") + (suite / "journey.ospml.inc").read_text()
        )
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
        subprocess.run([os.environ.get("OSPREY_BIN", "osprey"), "test", temp, *sys.argv[1:]],
                       check=True, timeout=120, env=env)


if __name__ == "__main__":
    main()
