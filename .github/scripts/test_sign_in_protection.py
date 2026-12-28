#!/usr/bin/env python3
"""Self-check for the sign-in guards. Run directly: python3 .github/scripts/test_sign_in_protection.py"""

import json
import re
from pathlib import Path

INFRA = Path(__file__).resolve().parents[2] / "infra"
realm = json.loads((INFRA / "keycloak/realm-export.json").read_text())
limited_paths = re.findall(r'regex: "(.+?)"', (INFRA / "k8s/istio-rate-limit.yml").read_text())


def is_limited(path):
    return any(re.fullmatch(pattern, path) for pattern in limited_paths)


assert realm["bruteForceProtected"] is True
assert "length(15)" in realm["passwordPolicy"]
# the browser never touches the Keycloak session, so a shorter idle limit is the real session length
assert realm["ssoSessionIdleTimeout"] == realm["ssoSessionMaxLifespan"] == 12 * 60 * 60
for client in realm["clients"]:
    assert client.get("secret", "${").startswith("${"), f"{client['clientId']}: secret in git"

for path in ("/gateway/login", "/gateway/register", "/gateway/login/", "/gateway/login?next=1"):
    assert is_limited(path), path
assert not is_limited("/gateway/refresh"), "every open tab renews its session"

print("ok")
