"""Build a real model through the CLI extracted from the release archive."""

import json
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory


def main(binary, request_path):
    request = json.loads(Path(request_path).read_text())
    request["preview"] = False
    capabilities = json.loads(subprocess.check_output([binary, "--capabilities"], timeout=10))
    if capabilities["schema"] != "occb-model-capabilities-v1":
        raise RuntimeError(f"unexpected capabilities document: {capabilities}")
    if capabilities["model_schema_version"] != request["model"]["schema_version"]:
        raise RuntimeError("smoke test model and packaged CLI advertise different schema versions")
    build = capabilities["operations"]["build"]
    request_schema = json.loads(
        subprocess.check_output([binary, "--schema", build["request_schema"]], timeout=10)
    )
    if request_schema["properties"]["schema"]["const"] != request["schema"]:
        raise RuntimeError("packaged CLI advertises a different build request schema")
    with TemporaryDirectory(prefix="occt-package-") as directory:
        output = Path(directory) / "build"
        result = subprocess.run(
            [binary, *build["args"], capabilities["stdin_argument"], str(output)],
            input=json.dumps(request).encode("utf-8"),
            stdout=subprocess.DEVNULL,
            stderr=subprocess.PIPE,
            timeout=60,
        )
        stderr = result.stderr.decode("utf-8", errors="replace")
        if result.returncode:
            raise RuntimeError(f"packaged occt-model exited with code {result.returncode}\n{stderr}")
        report = json.loads(stderr.splitlines()[-1])
        if report["schema"] != "occb-model-report-v1" or report["status"] != "built":
            raise RuntimeError(f"unexpected build report: {report}")
        if report != json.loads((output / "report.json").read_text()):
            raise RuntimeError("stderr report differs from report.json")
        for kind in ("model", "step"):
            artifact = output / report["artifacts"][kind]
            if not artifact.is_file() or not artifact.stat().st_size:
                raise RuntimeError(f"missing or empty {kind} artifact: {artifact}")


if __name__ == "__main__":
    main(*sys.argv[1:])
