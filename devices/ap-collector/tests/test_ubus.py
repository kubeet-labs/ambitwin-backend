import contextlib
import http.client
import json
import socket
import threading
import time

import pytest

from app.config import AccessPoint
from app.ubus import (
    NULL_SESSION,
    ApSession,
    UbusError,
    UbusState,
    UbusStatusError,
    connected_count,
    login,
)

URL = "http://ap-a.example/ubus"


def _ok(payload=None):
    result = [0] if payload is None else [0, payload]
    return json.dumps({"jsonrpc": "2.0", "id": 1, "result": result}).encode()


def _status(code):
    return json.dumps({"jsonrpc": "2.0", "id": 1, "result": [code]}).encode()


def _mock_answers(monkeypatch, *answers: bytes | Exception):
    """Each answer is given, or raised, in call order. Returns the calls made."""
    calls = []

    def fake(url, body, timeout):
        calls.append((url, json.loads(body), timeout))
        answer = answers[len(calls) - 1]
        if isinstance(answer, Exception):
            raise answer
        return answer

    monkeypatch.setattr("app.ubus._post", fake)
    return calls


def _method_of(call) -> str:
    return call[1]["params"][2]


def _ap(**overrides) -> AccessPoint:
    fields = {
        "name": "ap-a",
        "url": URL,
        "username": "collector",
        "password": "collector",
        "ifaces": ["wlan0"],
    }
    fields.update(overrides)
    return AccessPoint(**fields)


def _status_of(*networks: tuple[str, int]) -> bytes:
    """`hostapd_cli status` as rpcd's `file exec` wraps it: one block per network on the radio."""
    lines = ["state=ENABLED", "phy=phy0", "num_sta_non_erp=0"]
    for i, (iface, count) in enumerate(networks):
        lines += [f"bss[{i}]={iface}", f"bssid[{i}]=02:00:00:00:00:0{i}", f"ssid[{i}]=Office"]
        lines.append(f"num_sta[{i}]={count}")
    return _ok({"code": 0, "stdout": "\n".join(lines) + "\n"})


def test_login_returns_token_on_success(monkeypatch):
    _mock_answers(monkeypatch, _ok({"ubus_rpc_session": "tok123"}))

    token = login(URL, "collector", "collector", timeout=3)

    assert token == "tok123"


def test_login_sends_null_session_and_correct_params(monkeypatch):
    calls = _mock_answers(monkeypatch, _ok({"ubus_rpc_session": "tok123"}))

    login(URL, "alice", "s3cret", timeout=3)

    ((url, body, timeout),) = calls
    assert (url, timeout) == (URL, 3)
    assert body["method"] == "call"
    assert body["params"] == [
        NULL_SESSION,
        "session",
        "login",
        {"username": "alice", "password": "s3cret"},
    ]


def test_login_wrong_password_raises_permission_denied(monkeypatch):
    _mock_answers(monkeypatch, _status(UbusState.UBUS_STATUS_PERMISSION_DENIED.value))

    with pytest.raises(UbusStatusError) as exc_info:
        login(URL, "collector", "wrong", timeout=3)

    assert exc_info.value.status == UbusState.UBUS_STATUS_PERMISSION_DENIED


def test_login_missing_token_raises(monkeypatch):
    _mock_answers(monkeypatch, _ok({}))

    with pytest.raises(UbusError):
        login(URL, "collector", "collector", timeout=3)


def test_login_unknown_status_code_raises_ubus_error_not_status_error(monkeypatch):
    _mock_answers(monkeypatch, _status(99))

    with pytest.raises(UbusError) as exc_info:
        login(URL, "collector", "collector", timeout=3)

    assert not isinstance(exc_info.value, UbusStatusError)


def test_login_top_level_json_rpc_error_raises(monkeypatch):
    body = json.dumps(
        {"jsonrpc": "2.0", "id": 1, "error": {"code": -32000, "message": "boom"}}
    ).encode()
    _mock_answers(monkeypatch, body)

    with pytest.raises(UbusError):
        login(URL, "collector", "collector", timeout=3)


@pytest.mark.parametrize("body", [b"not json", b"[]", b"\x80"], ids=["text", "list", "not utf-8"])
def test_login_answer_that_is_not_a_json_object_raises(monkeypatch, body):
    _mock_answers(monkeypatch, body)

    with pytest.raises(UbusError):
        login(URL, "collector", "collector", timeout=3)


def test_login_response_with_no_result_or_error_raises(monkeypatch):
    body = json.dumps({"jsonrpc": "2.0", "id": 1}).encode()
    _mock_answers(monkeypatch, body)

    with pytest.raises(UbusError):
        login(URL, "collector", "collector", timeout=3)


@pytest.mark.parametrize(
    "error",
    [
        ConnectionRefusedError("connection refused"),
        TimeoutError(),
        http.client.RemoteDisconnected("closed"),
        http.client.IncompleteRead(b""),
        http.client.InvalidURL("nonnumeric port"),
    ],
    ids=lambda error: type(error).__name__,
)
def test_login_unreachable_ap_raises(monkeypatch, error):
    _mock_answers(monkeypatch, error)

    with pytest.raises(UbusError):
        login(URL, "collector", "collector", timeout=3)


def test_login_url_without_a_scheme_raises():
    with pytest.raises(UbusError):
        login("ap-a.example/ubus", "collector", "collector", timeout=3)


def test_connected_count_asks_the_router_for_a_number_and_nothing_else(monkeypatch):
    calls = _mock_answers(monkeypatch, _status_of(("wlan0", 12)))

    assert connected_count(URL, "tok", "wlan0", timeout=3) == 12
    assert calls[0][1]["params"] == [
        "tok",
        "file",
        "exec",
        {"command": "/usr/sbin/hostapd_cli", "params": ["-i", "wlan0", "status"]},
    ]


def test_connected_count_ignores_the_radios_other_networks(monkeypatch):
    _mock_answers(monkeypatch, _status_of(("wlan0", 12), ("wlan0-guest", 30)))

    assert connected_count(URL, "tok", "wlan0-guest", timeout=3) == 30


@pytest.mark.parametrize(
    "body",
    [
        _status_of(("wlan1", 12)),
        _ok({"code": 255, "stderr": "Failed to connect to hostapd"}),
        _ok({"code": 0, "stdout": "bss[0]=wlan0\n"}),
        _ok({"code": 0, "stdout": "bss[0]=wlan0\nnum_sta[0]=many\n"}),
        _ok({}),
    ],
    ids=["other-interface", "hostapd-down", "no-count", "not-a-number", "empty"],
)
def test_connected_count_without_a_count_raises_rather_than_reading_zero(monkeypatch, body):
    _mock_answers(monkeypatch, body)

    with pytest.raises(UbusError):
        connected_count(URL, "tok", "wlan0", timeout=3)


def test_session_logs_in_once_and_reuses_cached_token(monkeypatch):
    calls = _mock_answers(
        monkeypatch,
        _ok({"ubus_rpc_session": "tok1"}),
        _status_of(("wlan0", 12)),
        _status_of(("wlan0", 13)),
    )
    session = ApSession(_ap(), timeout=3)

    assert [session.connected(), session.connected()] == [12, 13]
    assert sum(1 for c in calls if _method_of(c) == "login") == 1


def test_session_retries_once_on_expired_session(monkeypatch):
    calls = _mock_answers(
        monkeypatch,
        _ok({"ubus_rpc_session": "tok1"}),
        _status(UbusState.UBUS_STATUS_PERMISSION_DENIED.value),
        _ok({"ubus_rpc_session": "tok2"}),
        _status_of(("wlan0", 12)),
    )
    session = ApSession(_ap(), timeout=3)

    assert session.connected() == 12
    assert sum(1 for c in calls if _method_of(c) == "login") == 2


def test_session_raises_after_second_consecutive_permission_denied(monkeypatch):
    calls = _mock_answers(
        monkeypatch,
        _ok({"ubus_rpc_session": "tok1"}),
        _status(UbusState.UBUS_STATUS_PERMISSION_DENIED.value),
        _ok({"ubus_rpc_session": "tok2"}),
        _status(UbusState.UBUS_STATUS_PERMISSION_DENIED.value),
    )
    session = ApSession(_ap(), timeout=3)

    with pytest.raises(UbusStatusError):
        session.connected()

    assert len(calls) == 4


def test_session_does_not_retry_on_transport_failure(monkeypatch):
    calls = _mock_answers(
        monkeypatch,
        _ok({"ubus_rpc_session": "tok1"}),
        ConnectionRefusedError("connection refused"),
    )
    session = ApSession(_ap(), timeout=3)

    with pytest.raises(UbusError):
        session.connected()

    assert len(calls) == 2


def test_session_adds_up_its_interfaces_even_on_one_radio(monkeypatch):
    radio = _status_of(("wlan0", 12), ("wlan0-guest", 30))
    _mock_answers(monkeypatch, _ok({"ubus_rpc_session": "tok1"}), radio, radio)
    session = ApSession(_ap(ifaces=["wlan0", "wlan0-guest"]), timeout=3)

    assert session.connected() == 42


@pytest.mark.parametrize(
    "start",
    [b"HTTP/1.1 200 OK\r\nContent-Length: 100000\r\n\r\n", b"HTTP/1.1 200 OK\r\nX-Slow: "],
    ids=["body", "headers"],
)
def test_a_router_that_never_finishes_its_answer_is_given_up(start):
    def drip():
        connection, _ = server.accept()
        with connection, contextlib.suppress(OSError):
            connection.sendall(start)
            while True:
                connection.sendall(b" ")
                time.sleep(0.05)

    with socket.create_server(("127.0.0.1", 0)) as server:
        threading.Thread(target=drip, daemon=True).start()
        began = time.monotonic()
        with pytest.raises(UbusError):
            login(f"http://127.0.0.1:{server.getsockname()[1]}/ubus", "u", "p", timeout=1)

    assert time.monotonic() - began < 3
