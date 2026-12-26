import os
import platform
import subprocess
import tarfile
import tomllib
import urllib.request
from pathlib import Path

PATHS = ("src/", "c/", "package.blood", "package.lock")
NODE = True
WORKLOAD = "Commands of the built program against a synthetic machine, including process startup"
SCENE = None


def install():
    version = tomllib.loads(Path(".mise.toml").read_text())["tools"]["github:anomalyco/blood"]
    machine = {"x86_64": "x86_64", "aarch64": "arm64"}[platform.machine()]
    name = f"blood-{version}-linux-{machine}"
    url = f"https://github.com/anomalyco/blood/releases/download/v{version}/{name}.tar.gz"
    tools = Path(os.environ["RUNNER_TEMP"], "blood")
    with urllib.request.urlopen(url, timeout=60) as answer:
        with tarfile.open(fileobj=answer, mode="r|gz") as archive:
            archive.extractall(tools, filter="data")
    (program,) = tools.glob("**/blood")
    os.environ["PATH"] = f"{program.parent}:{os.environ['PATH']}"


def prepare(root):
    def run(*command):
        subprocess.run(command, cwd=root, check=True)

    run(".repo/sqlite")
    run(".repo/page")
    run("blood", "pkg", "fetch")
    run("blood", "build", "skep.main", "--dev", "-o", "target/skep")
    run("blood", "build", "skep.tried.main", "--dev", "-o", "target/tried")
    return [f"{root}/target/tried", f"{root}/target/skep"]
