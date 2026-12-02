"""Check the deployed Laravel Rust app, not a synthesized edge health response."""
import json
import os
import sys
import urllib.error
import urllib.request

base = sys.argv[1].rstrip("/")
token = os.environ["GREGALE_SMOKE_TOKEN"]
if not base.startswith("https://") and not base.startswith("http://127.0.0.1:"):
    raise SystemExit("Use the HTTPS deployment URL or a localhost test server.")


class NoRedirect(urllib.request.HTTPRedirectHandler):
    def redirect_request(self, *args, **kwargs):
        return None


client = urllib.request.build_opener(NoRedirect)


def request(path, method="GET", *, authenticated=True):
    headers = {"Authorization": f"Bearer {token}"} if authenticated and token else {}
    req = urllib.request.Request(base + path, headers=headers, method=method)
    try:
        with client.open(req, timeout=60) as res:
            return res.status, json.load(res)
    except urllib.error.HTTPError as err:
        return err.code, {}


if token:
    anonymous, _ = request("/api/version", authenticated=False)
    assert anonymous in (401, 403), f"Expected auth rejection, got {anonymous}"
status, version = request("/api/version")
assert status == 200 and version["framework"] == "Laravel Rust", (status, version)
assert version["migration_credential_visible"] is False, "Runtime received migration credential"
status, created = request("/api/markers", "POST")
assert status == 201 and isinstance(created.get("id"), int), (status, created)
status, read = request("/api/markers")
assert status == 200 and read == created, (status, created, read)
print(f'Laravel Rust {version["version"]}: wrote and read marker {created["id"]}; migration credential absent from runtime.')
