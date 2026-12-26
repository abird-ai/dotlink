"""Exercise the stock installer against this run's native release artifact only."""
import hashlib
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile
import threading


ROOT = Path(__file__).resolve().parents[1]


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def check(bundle, home):
    system = platform.system()
    machine = platform.machine().lower()
    arch = {"amd64": "x86_64", "arm64": "aarch64"}.get(machine, machine)
    windows = system == "Windows"
    os_name = {"Linux": "linux", "Windows": "windows", "Darwin": "macos"}[system]
    suffix = ".exe" if windows else ""
    asset = bundle / f"dotlink-{os_name}-{arch}{suffix}"
    version = (bundle / "VERSION").read_text().strip()
    checksum = (bundle / (asset.name + ".sha256")).read_bytes()
    expected = digest(asset)
    if not version or checksum.split() != [expected.encode(), asset.name.encode()]:
        raise ValueError(f"Invalid release inputs for {asset.name}")

    class Release(BaseHTTPRequestHandler):
        def do_GET(self):
            if self.path == "/" + asset.name:
                self.send_response(200)
                self.send_header("Content-Length", str(asset.stat().st_size))
                self.end_headers()
                with asset.open("rb") as stream:
                    shutil.copyfileobj(stream, self.wfile)
            elif self.path == "/" + asset.name + ".sha256":
                self.send_response(200)
                self.send_header("Content-Length", str(len(checksum)))
                self.end_headers()
                self.wfile.write(checksum)
            else:
                self.send_error(404)

    with ThreadingHTTPServer(("127.0.0.1", 0), Release) as server:
        dest = home / "private bin" / ("dotlink" + suffix)
        env = {k: os.environ[k] for k in ("PATH", "SystemRoot", "PATHEXT", "COMSPEC") if k in os.environ}
        env.update({key: str(home) for key in ("HOME", "USERPROFILE", "TMPDIR", "TEMP", "TMP")})
        env.update(DOTLINK_RELEASE_BASE_URL=f"http://127.0.0.1:{server.server_port}",
                   DOTLINK_VERSION="v" + version, DOTLINK_INSTALL_DIR=str(dest.parent),
                   NO_PROXY="127.0.0.1")
        installer = (["pwsh", "-NoProfile", "-NonInteractive", "-File", ROOT / "install.ps1"]
                     if windows else ["sh", ROOT / "install.sh"])

        def run(args, *, failure=False):
            result = subprocess.run(args, env=env, cwd=home, timeout=60, text=True,
                                    stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
            if (result.returncode != 0) != failure:
                raise RuntimeError(f"Unexpected exit {result.returncode}: {result.stdout}")
            return result.stdout.strip()

        worker = threading.Thread(target=server.serve_forever)
        worker.start()
        try:
            run(installer)
            if digest(dest) != expected or run([dest, "--version"]) != "dotlink v" + version:
                raise RuntimeError("Installed executable does not match release")
            original = dest.stat()
            if "already up to date" not in run(installer):
                raise RuntimeError("Reinstall did not recognize the existing executable")
            checksum = b"0" * 64 + checksum[64:]
            if "SHA-256 verification failed" not in run(installer, failure=True):
                raise RuntimeError("Expected an explicit checksum refusal")
            if not os.path.samestat(original, dest.stat()) or digest(dest) != expected:
                raise RuntimeError("Reinstall or rejected update replaced the executable")
        finally:
            server.shutdown()
            worker.join()
    print(f"{asset.name} v{version}: install, version, reinstall and checksum refusal passed")


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(prefix="dotlink-native-") as tmp:
        check(Path(sys.argv[1]).resolve(), Path(tmp))
