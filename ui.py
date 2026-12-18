"""Local replay viewer. Run from the project root."""
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
import json
import csv
import manual
import kickoff
import io
import re
import subprocess
import threading

busy = threading.Lock()
root = Path("replays")


class Viewer(BaseHTTPRequestHandler):
    def reply(self, data, mime="application/json"):
        self.send_response(200)
        self.send_header("Content-Type", mime)
        self.send_header("Cache-Control", "no-store")
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        if self.path == "/":
            return self.reply(Path("viewer.html").read_bytes(), "text/html; charset=utf-8")
        if self.path == "/models":
            return self.reply(json.dumps(["TBA Michigan calibration"] if Path("games/2025-calibrated.game").exists() else []).encode())
        if self.path == "/history":
            batches = {}
            for file in sorted(root.glob("*/match.txt"), reverse=True):
                if (file.parent / "trace.csv").exists():
                    batches[file.parent.name] = file.read_text().split()
            return self.reply(json.dumps(batches).encode())
        if re.fullmatch(r"/[0-9]+/(trace\.csv|evolution\.csv|results\.csv|season\.game)", self.path):
            file = root / self.path[1:]
            if file.is_file():
                return self.reply(file.read_bytes(), "text/plain")
        self.send_error(404)

    def do_POST(self):
        if self.headers.get("Origin") != "http://127.0.0.1:8765":
            return self.send_error(403)
        if self.path == "/manual":
            length = int(self.headers.get("Content-Length", "0"))
            if not 0 < length <= 50_000_000:
                return self.send_error(413)
            try:
                result = manual.draft(self.rfile.read(length))
            except (ValueError, OSError, subprocess.TimeoutExpired) as exc:
                result = {"error": str(exc)}
            return self.reply(json.dumps(result).encode())
        stress = re.fullmatch(r"/study/([0-9]+)/kickoff", self.path)
        if stress:
            if not busy.acquire(False):
                return self.send_error(409)
            try:
                length = int(self.headers.get('Content-Length','0'))
                if not 0 < length <= 4096:
                    return self.send_error(400)
                body = json.loads(self.rfile.read(length))
                directory = root / stress[1]
                seed, n, *_ = (directory/'match.txt').read_text().split()
                source = (directory/'season.game').read_text()
                data = kickoff.study(source, min(100,int(n)), int(seed),
                                     body['limits'], body['estimates'])
                return self.reply(json.dumps(dict(report=kickoff.report(data))).encode())
            except (ValueError, TypeError, KeyError, OSError, subprocess.CalledProcessError) as exc:
                return self.reply(json.dumps(dict(error=str(exc))).encode())
            finally:
                busy.release()
        evolution = re.fullmatch(r"/study/([0-9]+)/evolve", self.path)
        if evolution:
            directory = root / evolution[1]
            try:
                seed, n, *_ = (directory/'match.txt').read_text().split()
                season = directory/'season.game'
                if '\nstrategy ' not in season.read_text():
                    return self.send_error(400)
            except (ValueError, OSError):
                return self.send_error(400)
            if not busy.acquire(False):
                return self.send_error(409)
            try:
                output = subprocess.check_output(['target/release/frcsim', season,
                    str(min(100, int(n))), seed, '--evolve', '6'], text=True)
                (directory/'evolution.csv').write_text(output)
                return self.reply(json.dumps(list(csv.DictReader(io.StringIO(output)))).encode())
            except subprocess.CalledProcessError:
                return self.send_error(500)
            finally:
                busy.release()
        study = re.fullmatch(r"/study/([0-9]+)/(sensitivity|events)", self.path)
        if study:
            length = int(self.headers.get("Content-Length", "0"))
            if not 0 < length <= 2048:
                return self.send_error(400)
            directory = root / study[1]
            try:
                spec = json.loads(self.rfile.read(length))
                seed, n, *_ = (directory / 'match.txt').read_text().split()
                with (directory / 'results.csv').open() as f:
                    allowed = {r[1] for r in csv.reader(f) if r[0] == 'build'}
                names = [spec['candidate'], spec['other']]
                if not all(name in allowed for name in names):
                    return self.send_error(400)
            except (ValueError, KeyError, TypeError, OSError):
                return self.send_error(400)
            count = '100' if study[2] == 'events' else str(min(1000,int(n)))
            if not busy.acquire(False):
                return self.send_error(409)
            try:
                output = subprocess.check_output(['target/release/frcsim', directory/'season.game',
                    count,seed,'--'+study[2],*names],text=True)
                return self.reply(json.dumps(list(csv.DictReader(io.StringIO(output)))).encode())
            except subprocess.CalledProcessError:
                return self.send_error(500)
            finally:
                busy.release()
        match = re.fullmatch(r"/run/(?:calibrated/|rebuilt/|strategy/)?([0-9]{1,4})/([0-9]{1,10})", self.path)
        if not match or not 1 <= int(match[1]) <= 1000:
            return self.send_error(400)
        if not busy.acquire(False):
            return self.send_error(409)
        try:
            season = "games/2025-calibrated.game" if self.path.startswith("/run/calibrated/") else "games/2025.game"
            if self.path.startswith("/run/rebuilt/"):
                season = "games/2026.game"
            if self.path.startswith("/run/strategy/"):
                season = "games/2026-strategy.game"
            result = subprocess.run(["target/release/frcsim", season, *match.groups()],
                                    stdout=subprocess.DEVNULL)
            if result.returncode:
                return self.send_error(500)
            self.reply(b"{}")
        finally:
            busy.release()


if __name__ == "__main__":
    subprocess.run(["cargo", "build", "--release"], check=True)
    print("Open http://127.0.0.1:8765", flush=True)
    ThreadingHTTPServer(("127.0.0.1", 8765), Viewer).serve_forever()
