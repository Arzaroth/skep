import hashlib
import os
import platform
import re
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
import urllib.request
from functools import cache
from pathlib import Path

PATHS = ("src/", "c/", "package.blood", "package.lock", ".mise.toml")
NODE = True
WORKLOAD = "Commands of the built program against a synthetic machine, including process startup"
SCENE = None


@cache
def download(version):
    machine = {"x86_64": "x86_64", "aarch64": "arm64"}[platform.machine()]
    name = f"blood-{version}-linux-{machine}.tar.gz"
    url = f"https://github.com/anomalyco/blood/releases/download/v{version}"
    with urllib.request.urlopen(f"{url}/SHA256SUMS.txt", timeout=60) as answer:
        sums = answer.read().decode().splitlines()
    tools = Path(os.environ["RUNNER_TEMP"], f"blood-{version}")
    with tempfile.TemporaryFile() as archive:
        with urllib.request.urlopen(f"{url}/{name}", timeout=60) as answer:
            shutil.copyfileobj(answer, archive)
        archive.seek(0)
        digest = hashlib.file_digest(archive, "sha256").hexdigest()
        if f"{digest}  {name}" not in sums:
            raise ValueError(f"Checksum mismatch for {name}")
        archive.seek(0)
        with tarfile.open(fileobj=archive, mode="r|gz") as tar:
            tar.extractall(tools, filter="data")
    (program,) = tools.glob("**/blood")
    return program


def pin(root, name):
    tool = tomllib.loads((root / ".mise.toml").read_text())["tools"].get(name)
    version = tool["version"] if isinstance(tool, dict) else tool
    if version is not None and not re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+", version):
        raise ValueError(f"Expected a numeric {name} pin in {root}/.mise.toml")
    return version


def locate(program, name, version):
    tool = f"{name}@{version}"
    subprocess.run(["mise", "install", tool], check=True)
    return subprocess.check_output(["mise", "which", program, "--tool", tool], text=True).strip()


def install(root=Path(".")):
    version = pin(root, "github:anomalyco/blood")
    if version is None:
        raise ValueError(f"Expected a Blood pin in {root}/.mise.toml")
    if os.getenv("GITHUB_ACTIONS") == "true":
        return download(version)
    return locate("blood", "github:anomalyco/blood", version)


def environment(root):
    # CI has no mise here and links with the LLD of the runner.
    if os.getenv("GITHUB_ACTIONS") == "true":
        return None
    # Revisions older than the LLD pin borrow the one of this checkout.
    version = pin(root, "conda:lld") or pin(Path("."), "conda:lld")
    linker = Path(locate("ld.lld", "conda:lld", version))
    # An option on a tool makes the shims of mise refuse a folder they do not trust.
    return os.environ | {
        "PATH": f"{linker.parent}{os.pathsep}{os.environ['PATH']}",
        "MISE_TRUSTED_CONFIG_PATHS": str(root),
    }


def prepare(root):
    blood = install(root)
    env = environment(root)

    def run(*command):
        subprocess.run(command, cwd=root, env=env, check=True)

    run(".repo/sqlite")
    run(".repo/page")
    run(blood, "pkg", "fetch")
    run(blood, "build", "skep.main", "--dev", "-o", "target/skep")
    run(blood, "build", "skep.tried.main", "--dev", "-o", "target/tried")
    return [f"{root}/target/tried", f"{root}/target/skep"]
