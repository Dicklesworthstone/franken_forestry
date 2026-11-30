"""Local fixture HTTP server for e2e/data_week1_capture.sh. Serves this directory on 127.0.0.1 only.

This is a FIXTURE server for the capture tool's integration test. It is not a publisher and the e2e fixture mode never
contacts one. Routes: /normal.txt, /sample.csv.gz (Content-Encoding: gzip, to prove the tool does not decode),
/terms.html (terms_changed.html while the control file says "changed"), /missing (404), /stall (never answers),
/redirect (302 to http://localhost:<port>/normal.txt). One JSON line per request goes to the request log.
"""

import argparse
import json
import os
import threading
import time
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

HERE = os.path.dirname(os.path.abspath(__file__))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--port-file", required=True)
    ap.add_argument("--log", required=True)
    ap.add_argument("--control", required=True)
    args = ap.parse_args()
    lock = threading.Lock()

    class Handler(BaseHTTPRequestHandler):
        protocol_version = "HTTP/1.1"

        def date_time_string(self, timestamp=None):
            return "Thu, 01 Jan 1970 00:00:00 GMT"

        def version_string(self):
            return "fixture"

        def log_message(self, *a):
            pass

        def do_GET(self):
            with lock, open(args.log, "a", encoding="utf-8") as f:
                f.write(json.dumps({"t": time.time(), "path": self.path, "ua": self.headers.get("User-Agent")}) + "\n")
            path = self.path.split("?")[0]
            headers, status, body = {}, 200, b""
            if path == "/stall":
                time.sleep(600)
                return
            if path == "/redirect":
                status, headers = 302, {"Location": f"http://localhost:{self.server.server_address[1]}/normal.txt"}
            elif path in ("/normal.txt", "/sample.csv.gz", "/terms.html"):
                name = path[1:]
                if name == "terms.html":
                    try:
                        with open(args.control, encoding="utf-8") as c:
                            if c.read().strip() == "changed":
                                name = "terms_changed.html"
                    except OSError:
                        pass
                with open(os.path.join(HERE, name), "rb") as f:
                    body = f.read()
                if name.endswith(".gz"):
                    headers = {"Content-Type": "application/gzip", "Content-Encoding": "gzip"}
            else:
                status, body = 404, b"not found"
            self.send_response(status)
            for k, v in headers.items():
                self.send_header(k, v)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

    httpd = ThreadingHTTPServer(("127.0.0.1", 0), Handler)
    httpd.daemon_threads = True
    with open(args.port_file, "w", encoding="utf-8") as f:
        f.write(str(httpd.server_address[1]))
    httpd.serve_forever()


if __name__ == "__main__":
    main()
