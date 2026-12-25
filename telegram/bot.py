#!/usr/bin/env python3
"""Telegram query/push example for taiwan-disaster-dispatch.

Standard library only. The bot token is read from the environment and is
never stored in this repository. Only chat IDs listed in
TELEGRAM_ALLOWED_CHAT_IDS may query data or subscribe to pushes.
"""
from __future__ import annotations

import argparse
import json
import os
import sys
import time
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path
from typing import Any

API_BASE = os.environ.get("DISPATCH_API_BASE", "http://127.0.0.1:8909").rstrip("/")
STATE_PATH = Path(os.environ.get("TELEGRAM_STATE_PATH", "telegram_subscriptions.json"))
PUSH_INTERVAL_SECS = int(os.environ.get("TELEGRAM_PUSH_INTERVAL_SECS", "1800"))
MAX_MESSAGE = 3900

HELP = """台灣災害統一調度媒合平台 / Taiwan disaster dispatch
/stats - 調度彙總（未結需求／缺口／媒合）
/demands [關鍵字] - 需求清單
/supplies [關鍵字] - 供給清單
/urgent - 緊急／高急迫未結需求
/subscribe [關鍵字] - 訂閱新需求推播
/unsubscribe - 取消訂閱
/subscriptions - 查看訂閱
/id - 顯示 chat id（設定白名單用）
也可直接輸入：彙總、需求、供給
非官方平台，不取代 119／110 與災害應變中心；緊急請先撥 119。"""
ALIASES = {"彙總": "/stats", "需求": "/demands", "供給": "/supplies"}

PUSH_HEADING = "🔔 新需求"
URGENCY = {"critical": "緊急", "high": "高", "medium": "中", "low": "低"}
CATEGORY = {"manpower": "人力", "goods": "物品", "equipment": "設備"}


def format_stats(data: dict[str, Any]) -> str:
    totals = data.get("totals") or {}
    urgency = data.get("open_by_urgency") or {}
    rate = totals.get("fulfilment_rate") or 0
    return (
        "📊 災害調度彙總\n"
        f"未結需求：{totals.get('open_demands', '?')}｜供給：{totals.get('supplies', '?')}（可用 {totals.get('active_supplies', '?')}）｜媒合：{totals.get('matches', '?')}\n"
        f"需求量：{totals.get('needed', '?')}｜已媒合：{totals.get('fulfilled', '?')}｜缺口：{totals.get('gap', '?')}｜覆蓋率：{rate:.0%}\n"
        f"急迫度（未結）：緊急 {urgency.get('critical', 0)}｜高 {urgency.get('high', 0)}｜中 {urgency.get('medium', 0)}｜低 {urgency.get('low', 0)}\n"
        "數量跨單位加總僅供概覽；緊急請先撥 119。"
    )


def format_demand(item: dict[str, Any]) -> str:
    place = f"{item.get('county_zh', '')}{item.get('township', '')}{item.get('area', '')}"
    lines = [
        f"🆘 [{URGENCY.get(str(item.get('urgency')), item.get('urgency', ''))}] "
        f"{item.get('item', '')}｜{CATEGORY.get(str(item.get('category')), item.get('category', ''))}",
        f"地點：{place}｜狀態：{item.get('status', '')}",
        f"數量：{item.get('quantity', '?')}{item.get('unit', '')}｜已媒合：{item.get('fulfilled', '?')}｜剩餘：{item.get('remaining', '?')}",
    ]
    if item.get("demo"):
        lines.append("（合成示範資料）")
    return "\n".join(lines)


def format_supply(item: dict[str, Any]) -> str:
    place = f"{item.get('county_zh', '')}{item.get('township', '')}"
    lines = [
        f"📦 {item.get('item', '')}｜{CATEGORY.get(str(item.get('category')), item.get('category', ''))}",
        f"來源：{item.get('provider_name', '')}（{place}）｜狀態：{item.get('status', '')}",
        f"數量：{item.get('quantity', '?')}{item.get('unit', '')}｜可用：{item.get('available', '?')}",
    ]
    if item.get("eta_hours") is not None:
        lines.append(f"可到達：約 {item['eta_hours']} 小時")
    if item.get("demo"):
        lines.append("（合成示範資料）")
    return "\n".join(lines)


def format_list(items: list[dict[str, Any]], heading: str, formatter: Any) -> str:
    if not items:
        return f"{heading}\n查無符合。"
    body = "\n\n".join(formatter(item) for item in items[:5])
    return clip(f"{heading}（共 {len(items)} 筆，顯示 {min(5, len(items))} 筆）\n\n{body}")


def open_demands() -> list[dict[str, Any]]:
    items = api_get("/api/demands").get("demands", [])
    return [d for d in items if d.get("status") not in {"completed", "cancelled"}]


def fetch_items(keyword: str = "") -> list[dict[str, Any]]:
    items = []
    for demand in open_demands():
        text = format_demand(demand)
        if keyword and keyword not in text:
            continue
        items.append({"id": str(demand.get("id", "")), "text": text})
    return [item for item in items if item["id"]]


def handle_command(command: str, arg: str) -> str | None:
    if command == "/stats":
        return format_stats(api_get("/api/stats"))
    if command == "/demands":
        items = open_demands()
        if arg:
            items = [d for d in items if arg in format_demand(d)]
        return format_list(items, "🆘 未結需求", format_demand)
    if command == "/supplies":
        items = [s for s in api_get("/api/supplies").get("supplies", []) if s.get("status") != "cancelled"]
        if arg:
            items = [s for s in items if arg in format_supply(s)]
        return format_list(items, "📦 供給清單", format_supply)
    if command == "/urgent":
        items = [d for d in open_demands() if d.get("urgency") in {"critical", "high"}]
        return format_list(items, "🚨 緊急／高急迫需求", format_demand)
    return None


def format_sample() -> str:
    return format_demand({"item": "飲用水 600ml", "category": "goods", "county_zh": "花蓮縣",
                            "township": "光復鄉", "urgency": "critical", "status": "pending",
                            "quantity": 5000, "fulfilled": 0, "remaining": 5000, "unit": "瓶", "demo": True})


def self_test_extra() -> None:
    assert "飲用水" in format_sample()
    assert "未結需求：6" in format_stats({"totals": {"open_demands": 6}, "open_by_urgency": {}})


def dry_run() -> str:
    return format_stats(api_get("/api/stats")) + "\n\n" + format_list(open_demands(), "🆘 未結需求", format_demand)


def allowed_chat_ids() -> set[str]:
    raw = os.environ.get("TELEGRAM_ALLOWED_CHAT_IDS", "")
    return {part.strip() for part in raw.split(",") if part.strip()}


def is_authorized(chat_id: Any) -> bool:
    return str(chat_id) in allowed_chat_ids()


def api_get(path: str, params: dict[str, Any] | None = None) -> dict[str, Any]:
    url = API_BASE + path
    if params:
        url += "?" + urllib.parse.urlencode(params)
    req = urllib.request.Request(url, headers={"Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=90) as resp:
        return json.loads(resp.read().decode("utf-8"))


def clip(text: str) -> str:
    return text if len(text) <= MAX_MESSAGE else text[: MAX_MESSAGE - 20] + "\n…（已截斷）"


def load_state() -> dict[str, Any]:
    if not STATE_PATH.exists():
        return {"subscriptions": {}}
    try:
        data = json.loads(STATE_PATH.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {"subscriptions": {}}
    if not isinstance(data.get("subscriptions"), dict):
        data["subscriptions"] = {}
    return data


def save_state(state: dict[str, Any]) -> None:
    tmp = STATE_PATH.with_suffix(STATE_PATH.suffix + ".tmp")
    tmp.write_text(json.dumps(state, ensure_ascii=False, indent=2), encoding="utf-8")
    tmp.replace(STATE_PATH)


def subscribe(chat_id: Any, keyword: str, state: dict[str, Any]) -> str:
    items = fetch_items(keyword)
    state["subscriptions"][str(chat_id)] = {
        "keyword": keyword,
        "seen_ids": [str(item["id"]) for item in items if item.get("id")],
    }
    save_state(state)
    return f"已訂閱「{keyword or '全部'}」推播（目前 {len(items)} 筆作為基準，不補推舊資料）。"


def new_push_messages(state: dict[str, Any]) -> list[tuple[str, str]]:
    """Return (chat_id, text) for newly seen matching items; updates state."""
    messages: list[tuple[str, str]] = []
    changed = False
    for chat_id, sub in list(state.get("subscriptions", {}).items()):
        keyword = str(sub.get("keyword") or "")
        items = fetch_items(keyword)
        seen = set(sub.get("seen_ids") or [])
        fresh = [item for item in items if str(item.get("id")) not in seen]
        if fresh:
            body = "\n\n".join(item["text"] for item in fresh[:5])
            messages.append((chat_id, clip(f"{PUSH_HEADING}（{keyword or '全部'}，共 {len(fresh)} 筆）\n\n{body}")))
        sub["seen_ids"] = [str(item["id"]) for item in items if item.get("id")]
        changed = True
    if changed:
        save_state(state)
    return messages


def handle_text(chat_id: Any, text: str, state: dict[str, Any]) -> str:
    text = (text or "").strip()
    if text in {"/id", "id"}:
        return f"chat id: {chat_id}\n請將此值加入 TELEGRAM_ALLOWED_CHAT_IDS 後重新啟動。"
    if not is_authorized(chat_id):
        return "未授權的 chat。請先傳 /id，並由管理者加入白名單。"
    if text in ALIASES:
        text = ALIASES[text]
    parts = text.split(maxsplit=1)
    command = parts[0].split("@", 1)[0].lower() if parts else ""
    arg = parts[1].strip() if len(parts) > 1 else ""
    try:
        if command in {"/start", "/help"}:
            return HELP
        if command == "/subscribe":
            return subscribe(chat_id, arg, state)
        if command == "/unsubscribe":
            existed = state["subscriptions"].pop(str(chat_id), None) is not None
            save_state(state)
            return "已取消訂閱。" if existed else "目前沒有訂閱。"
        if command == "/subscriptions":
            sub = state["subscriptions"].get(str(chat_id))
            return f"目前訂閱：{sub.get('keyword') or '全部'}" if sub else "目前沒有訂閱。"
        result = handle_command(command, arg)
        if result is not None:
            return result
    except Exception as exc:  # keep bot alive; never echo token-bearing URLs
        return f"查詢失敗：{type(exc).__name__}。請確認本機平台已啟動（{API_BASE}）。"
    return HELP


class Telegram:
    def __init__(self, token: str):
        self.base = f"https://api.telegram.org/bot{token}"

    def call(self, method: str, payload: dict[str, Any]) -> dict[str, Any]:
        req = urllib.request.Request(
            f"{self.base}/{method}",
            data=json.dumps(payload).encode("utf-8"),
            headers={"Content-Type": "application/json"},
        )
        with urllib.request.urlopen(req, timeout=40) as resp:
            return json.loads(resp.read().decode("utf-8"))

    def send(self, chat_id: Any, text: str) -> None:
        self.call("sendMessage", {"chat_id": chat_id, "text": clip(text), "disable_web_page_preview": True})


def run_bot() -> int:
    token = os.environ.get("TELEGRAM_BOT_TOKEN", "")
    if not token:
        print("TELEGRAM_BOT_TOKEN is required", file=sys.stderr)
        return 2
    if not allowed_chat_ids():
        print("TELEGRAM_ALLOWED_CHAT_IDS is empty; only /id will answer", file=sys.stderr)
    tg = Telegram(token)
    state = load_state()
    offset = 0
    next_push = time.monotonic() + PUSH_INTERVAL_SECS
    while True:
        try:
            data = tg.call("getUpdates", {"offset": offset, "timeout": 5})
            for update in data.get("result", []):
                offset = max(offset, int(update.get("update_id", 0)) + 1)
                message = update.get("message") or {}
                chat_id = (message.get("chat") or {}).get("id")
                if chat_id is not None and message.get("text"):
                    tg.send(chat_id, handle_text(chat_id, message["text"], state))
            if time.monotonic() >= next_push:
                for chat_id, text in new_push_messages(state):
                    if is_authorized(chat_id):
                        tg.send(chat_id, text)
                next_push = time.monotonic() + PUSH_INTERVAL_SECS
        except KeyboardInterrupt:
            return 0
        except Exception as exc:
            print(f"polling error: {type(exc).__name__}", file=sys.stderr)
            time.sleep(5)


def self_test() -> int:
    os.environ["TELEGRAM_ALLOWED_CHAT_IDS"] = "123"
    state: dict[str, Any] = {"subscriptions": {}}
    assert "未授權" in handle_text(999, "/help", state)
    assert "123" in handle_text(123, "/id", state)
    self_test_extra()
    print("self-test ok")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true", help="offline logic test")
    parser.add_argument("--dry-run", action="store_true", help="query local API and print, no Telegram")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if args.dry_run:
        print(dry_run())
        return 0
    return run_bot()


if __name__ == "__main__":
    raise SystemExit(main())
