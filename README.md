# Taiwan Disaster Dispatch — Match needs with supply, fast

> **Pain point:** Disaster needs and offers are coordinated by phone and chat. This matches demand with central/local/civil supply, tracks status and shows gaps on a map.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taiwan-disaster-dispatch && cd taiwan-disaster-dispatch && cargo run --release → http://127.0.0.1:8909`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 台灣災害統一調度媒合平台（taiwan-disaster-dispatch）

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-disaster-dispatch)](https://github.com/thorughbred78ai-svg/taiwan-disaster-dispatch/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![主畫面截圖 Screenshot](docs/screenshot.png)

**一行啟動 / Quick start：** `git clone https://github.com/thorughbred78ai-svg/taiwan-disaster-dispatch.git && cd taiwan-disaster-dispatch && cargo run --release`，然後開啟 <http://127.0.0.1:8909>。預編譯 binary（Linux x86_64）見 [Releases](https://github.com/thorughbred78ai-svg/taiwan-disaster-dispatch/releases)。

創作者：HHHuang。授權：MIT（見 LICENSE）。

> **非官方平台聲明**：本平台為民間自建工具，**不取代 119／110、縣市災害應變中心或任何官方調度管道**。緊急狀況請先撥打 119；官方人力與物資調度請依災害應變中心指示。本平台僅協助需求與供給的登記、媒合與追蹤，媒合結果仍須由調度人員確認。

Rust axum 單一服務（綁 `127.0.0.1:8909`，前端內嵌 binary、免金鑰、資料存本機 JSON），把災害應變中分散在各群組、表單與電話的需求與供給收斂到同一個調度畫面：

- **災區需求發布**：縣市（內建 22 縣市）／鄉鎮市區／區域地點、類別（人力／物品／設備）、品項、數量與單位、急迫度（緊急／高／中／低）、狀態追蹤
- **支援供給登記**：來源（中央機關／地方政府／民間團體／民眾）、單位名稱、所在縣市、類別、品項、數量單位、可到達時間（小時或說明）
- **媒合配對**：依類別（須相同）、品項相似度（中文 bigram）、同縣市／同區域、可覆蓋數量與到達時間評分建議；確認媒合即扣減需求剩餘量與供給可用量，取消媒合自動歸還；狀態流轉 待媒合 → 已媒合 → 配送中 → 完成（或取消）
- **地圖呈現**：MapLibre GL JS + OpenStreetMap／國土測繪中心 NLSC 底圖切換，需求點以縣市中心座標呈現、依急迫度著色（紅／橘／黃／藍）
- **即時影像面板**：地圖下方提供來源站連結入口（新分頁開啟、標示來源）——[水利署防災即時影像 tw.live/wra](https://tw.live/wra/)（河川／水門／滯洪池影像，派遣前先確認水勢）與[即時影像監視器 tw.live](https://tw.live/)（派遣路線與災區周邊現場）；僅連結、不內嵌或轉播串流，不假造座標或畫面
- **統計儀表板**：未結需求、缺口、媒合覆蓋率、可用供給、媒合件數、緊急需求；依類別與依縣市的「需求－已媒合－缺口－供給可用」對照表
- **個資最小化**：聯絡方式選填，公開頁面與 API 一律遮蔽（信箱 `a***@example.org`、電話僅留末 3 碼）；原則上僅於媒合確認後，由調度人員將聯絡方式提供給媒合對方。本機無登入版本不經 HTTP 回傳原始聯絡方式
- **示範資料**：首次啟動自動載入花蓮光復／馬太鞍情境啟發的**合成示範資料**（6 筆需求＋6 筆供給，皆標「示範」），頁首可一鍵重設；非真實需求或供給
- **雙語介面**：頁首按鈕即時切換繁體中文 / English（字典 i18n + MutationObserver），偏好存 localStorage（`taiwan-disaster-dispatch-lang`）

## 既有平台查詢結論（為何自建）

2026-12 查詢台灣與國外既有開源方案，結論是**台灣無合適的統一調度 MIT 平台可直接採用**，故自建本專案：

| 方案 | 查詢結論 |
|---|---|
| CivicTech 台東志工管理 | MIT OR Apache-2.0 雙授權，但定位是志工管理，非災害需求／供給統一調度媒合 |
| RescueHero（馬太鞍事件啟發） | Java 專案，授權不明，不宜複製或衍生 |
| Bifrost 物資專案 | 舊專案，未持續維護，不適合作為現行調度平台基礎 |
| Sahana Eden | MIT OR Apache-2.0 雙授權的國外災害管理平台，**借鑑**其需求媒合、捐贈者／志工管理與地圖呈現概念；本專案為獨立實作，未複製其程式碼 |
| Ushahidi | AGPL 授權，**僅借鑑**群眾通報地圖的設計概念，不複製任何程式碼（避免 AGPL 義務擴及本 MIT 專案） |
| HOT（Humanitarian OpenStreetMap Team）工具 | 僅借鑑人道地圖協作概念，未採用其程式碼 |

## API

```bash
curl http://127.0.0.1:8909/api/health
curl http://127.0.0.1:8909/api/counties
curl http://127.0.0.1:8909/api/demands          # 聯絡方式遮蔽
curl http://127.0.0.1:8909/api/supplies         # 聯絡方式遮蔽
curl http://127.0.0.1:8909/api/suggestions      # 全部未結需求的建議媒合
curl "http://127.0.0.1:8909/api/suggestions?demand_id=d-000002"
curl http://127.0.0.1:8909/api/matches
curl http://127.0.0.1:8909/api/stats

# 發布需求（county 為代碼，見 /api/counties；category: manpower|goods|equipment；
# urgency: critical|high|medium|low；contact 選填且公開遮蔽）
curl -X POST http://127.0.0.1:8909/api/demands -H 'content-type: application/json' \
  -d '{"county":"hualien","township":"光復鄉","area":"大馬村","category":"goods","item":"飲用水 600ml","quantity":5000,"unit":"瓶","urgency":"critical","contact_name":"窗口","contact":"demo@example.org"}'

# 登記供給（provider_type: central|local|ngo|public；eta_hours 可到達小時數）
curl -X POST http://127.0.0.1:8909/api/supplies -H 'content-type: application/json' \
  -d '{"provider_type":"ngo","provider_name":"民間團體","county":"hualien","category":"goods","item":"飲用水 600ml","quantity":3000,"unit":"瓶","eta_hours":4}'

# 確認媒合（扣減需求剩餘量與供給可用量；類別須相同、數量不可超額）
curl -X POST http://127.0.0.1:8909/api/matches -H 'content-type: application/json' \
  -d '{"demand_id":"d-000002","supply_id":"s-000008","quantity":3000}'

# 狀態更新：媒合 matched|delivering|completed|cancelled（取消自動歸還數量）
curl -X POST http://127.0.0.1:8909/api/matches/m-000013/status -H 'content-type: application/json' -d '{"status":"delivering"}'
# 需求 pending|matched|delivering|completed|cancelled（取消釋放其媒合）
curl -X POST http://127.0.0.1:8909/api/demands/d-000002/status -H 'content-type: application/json' -d '{"status":"cancelled"}'
# 供給 active|cancelled（取消釋放其媒合）
curl -X POST http://127.0.0.1:8909/api/supplies/s-000008/status -H 'content-type: application/json' -d '{"status":"cancelled"}'

# 重設為合成示範資料（清除目前全部紀錄）
curl -X POST http://127.0.0.1:8909/api/demo/reset -H 'content-type: application/json' -d '{}'
```

## 資料與持久化

- 狀態存於 `data/state.json`（可用環境變數 `DISPATCH_DATA_DIR` 改目錄）；寫入採原子寫入（同目錄暫存檔 + fsync + rename），檔名固定、不接受使用者路徑（防路徑穿越）
- 上限：需求／供給／媒合各 5000 筆、請求 body 256 KB、欄位長度與數量範圍（0, 1,000,000] 皆驗證
- 原始聯絡方式僅存本機 JSON 檔，API 只回遮蔽值；`data/` 已列入 `.gitignore`，不會進版控
- 埠號可用環境變數 `PORT` 覆寫（預設 8909），仍只綁 `127.0.0.1`

## 建置與執行

```bash
cargo build --release
./target/release/taiwan-disaster-dispatch
# 開啟 http://127.0.0.1:8909
cargo test   # 含媒合扣減／取消歸還、建議評分、統計缺口、聯絡遮蔽測試
```

## systemd socket activation（閒置自動停）

程式支援 systemd socket activation（無額外依賴）：由 `taiwan-disaster-dispatch.socket` 常駐監聽 `127.0.0.1:8909`，第一個連線才喚醒 service（fd 3 傳入 listening socket，程式偵測 `LISTEN_FDS` 後接手）；閒置超過 `IDLE_TIMEOUT_SECS` 秒（service 預設 600，設 0 停用）自行 exit 0，socket 仍在、下次連線再喚醒。直接執行 binary 則照常自行 bind。unit 範例在 [`systemd/`](systemd/)（路徑為作者機器佈局，複製後請改 ExecStart / WorkingDirectory）：

```bash
cp systemd/taiwan-disaster-dispatch.service systemd/taiwan-disaster-dispatch.socket ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user disable --now taiwan-disaster-dispatch.service   # service 不要 enable
systemctl --user enable --now taiwan-disaster-dispatch.socket     # 只 enable socket
curl http://127.0.0.1:8909/                                      # 首次連線喚醒
```

## 記憶體分配器

全域分配器採 [mimalloc](https://github.com/microsoft/mimalloc)（feature `mimalloc`，預設啟用）；`cargo build --release --no-default-features` 可改回系統分配器。小型服務建議 `MIMALLOC_ARENA_EAGER_COMMIT=0 MIMALLOC_PURGE_DELAY=0` 降低閒置 RSS（unit 範例已設定）。

## 限制

- **非官方工具**：不取代 119／110 與災害應變中心；媒合建議僅供調度人員參考，確認前請人工核實需求真實性與供給可用性
- 僅綁 `127.0.0.1`、**無登入與權限控管**；對外部署前必須自行加反向代理、登入、存取控制與稽核，並評估個資法遵循（聯絡方式揭示原則見上）
- 地圖需求點為縣市中心座標（同縣市多筆略為偏移），非實際地址定位；不蒐集精確住址
- 即時影像僅為來源站連結入口（tw.live/wra、tw.live），本專案不內嵌、不轉播、不儲存影像；可用性與內容以來源站為準，看不到畫面或無法判讀不代表安全
- 數量加總跨單位僅供概覽；媒合評分是啟發式（品項相似度／區域／數量／到達時間），非最佳化求解
- 單機 JSON 持久化，適合小規模調度；大規模或多人同時編輯請改資料庫與交易控制
- 示範資料為合成情境，正式使用前請以「重設示範資料」後改登真實資料，或刪除 `data/state.json` 後以空白狀態啟動前先備份

---

## Telegram 查詢與推播範例

[`telegram/`](telegram/) 提供標準函式庫 Python Bot 範例：`/stats`、`/demands`、`/supplies`、`/urgent` 唯讀查詢與新需求訂閱推播。token 只走環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

## English

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-disaster-dispatch)](https://github.com/thorughbred78ai-svg/taiwan-disaster-dispatch/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![Screenshot](docs/screenshot.png)

**Quick start:** `git clone https://github.com/thorughbred78ai-svg/taiwan-disaster-dispatch.git && cd taiwan-disaster-dispatch && cargo run --release`, then open <http://127.0.0.1:8909>. Prebuilt binaries (Linux x86_64) are on [Releases](https://github.com/thorughbred78ai-svg/taiwan-disaster-dispatch/releases).

Creator: HHHuang. License: MIT OR Apache-2.0 (see LICENSE).

> **Unofficial platform notice:** this is a community-built tool. It **does not replace 119 / 110, county/city disaster response centers, or any official dispatch channel**. In an emergency call 119 first; follow the disaster response center for official manpower and supplies. This platform only helps register, match and track needs and offers; every match still needs dispatcher confirmation.

A single Rust axum service (bound to `127.0.0.1:8909`, front end embedded in the binary, no API key, state in a local JSON file) that brings disaster needs and offers — otherwise scattered across chat groups, forms and phone calls — onto one dispatch screen:

- **Publish disaster-area needs**: county/city (all 22 built in), township/district, area/place, category (manpower / goods / equipment), item, quantity and unit, urgency (critical / high / medium / low), status tracking
- **Register support offers**: provider type (central agency / local government / civil group / member of the public), organisation name, home county/city, category, item, quantity and unit, arrival time (hours or a note)
- **Matching**: candidates scored by category (must match), item similarity (Chinese-aware bigrams), same county / region, coverable quantity and arrival time; confirming a match deducts the demand remainder and the supply availability, cancelling returns both; status flow pending -> matched -> delivering -> completed (or cancelled)
- **Map**: MapLibre GL JS with OpenStreetMap / NLSC (National Land Surveying and Mapping Center) basemap switch; demand points at county/city centres, coloured by urgency (red / orange / yellow / blue)
- **Live camera panel**: source-site links below the map (open in a new tab, source labelled) — [Water Resources Agency disaster-prevention live cameras at tw.live/wra](https://tw.live/wra/) (rivers / sluice gates / detention ponds; check water conditions before dispatch) and the [tw.live live camera monitor](https://tw.live/) (dispatch routes and conditions around the affected area); links only — no embedded or relayed streams, and no fabricated coordinates or imagery
- **Dashboard**: open needs, gap, match coverage, available offers, match count, critical needs; gap tables by category and by county/city (needed - matched - gap - supply available)
- **Data minimisation**: contact details are optional and always masked on public pages and in the API (email `a***@example.org`, phone keeps only the last 3 digits); in principle dispatchers share contacts only with the matched counterpart after confirmation. This no-login local build never returns raw contacts over HTTP
- **Demo data**: first run seeds a **synthetic demo scenario** inspired by Hualien Guangfu / Matai'an (6 needs + 6 offers, all marked Demo), resettable from the header; not real needs or offers
- **Bilingual UI**: header toggle switches Traditional Chinese / English instantly (dictionary i18n + MutationObserver); preference stored in localStorage (`taiwan-disaster-dispatch-lang`)

## Existing-platform survey (why build our own)

A December 2026 survey of Taiwanese and international open-source options concluded that **Taiwan has no suitable unified-dispatch MIT platform to adopt directly**, so this project was built from scratch:

| Option | Survey conclusion |
|---|---|
| CivicTech Taitung volunteer management | MIT-licensed, but scoped to volunteer management, not unified disaster need/offer dispatch and matching |
| RescueHero (inspired by the Matai'an event) | Java project with unclear licensing; not safe to copy or derive from |
| Bifrost supplies project | Older, unmaintained project; not a sound base for a current dispatch platform |
| Sahana Eden | MIT-licensed international disaster-management platform; its need-matching, donor/volunteer management and mapping **concepts** informed this design. This is an independent implementation; no code was copied |
| Ushahidi | AGPL-licensed; only its crowdsourced-report map **design concept** was referenced, with no code copied (keeping AGPL obligations out of this MIT project) |
| HOT (Humanitarian OpenStreetMap Team) tools | Humanitarian mapping collaboration concepts only; no code adopted |

## API

```bash
curl http://127.0.0.1:8909/api/health
curl http://127.0.0.1:8909/api/counties
curl http://127.0.0.1:8909/api/demands          # contacts masked
curl http://127.0.0.1:8909/api/supplies         # contacts masked
curl http://127.0.0.1:8909/api/suggestions      # suggestions for all open needs
curl "http://127.0.0.1:8909/api/suggestions?demand_id=d-000002"
curl http://127.0.0.1:8909/api/matches
curl http://127.0.0.1:8909/api/stats

# Publish a need (county is a code, see /api/counties; category: manpower|goods|equipment;
# urgency: critical|high|medium|low; contact optional and masked publicly)
curl -X POST http://127.0.0.1:8909/api/demands -H 'content-type: application/json' \
  -d '{"county":"hualien","township":"Guangfu Township","area":"Dama Village","category":"goods","item":"Drinking water 600 ml","quantity":5000,"unit":"bottles","urgency":"critical","contact_name":"Desk","contact":"demo@example.org"}'

# Register an offer (provider_type: central|local|ngo|public; eta_hours = arrival in hours)
curl -X POST http://127.0.0.1:8909/api/supplies -H 'content-type: application/json' \
  -d '{"provider_type":"ngo","provider_name":"Civil group","county":"hualien","category":"goods","item":"Drinking water 600 ml","quantity":3000,"unit":"bottles","eta_hours":4}'

# Confirm a match (deducts demand remainder and supply availability;
# categories must match and quantity must not exceed either side)
curl -X POST http://127.0.0.1:8909/api/matches -H 'content-type: application/json' \
  -d '{"demand_id":"d-000002","supply_id":"s-000008","quantity":3000}'

# Status updates: match matched|delivering|completed|cancelled (cancel returns quantities)
curl -X POST http://127.0.0.1:8909/api/matches/m-000013/status -H 'content-type: application/json' -d '{"status":"delivering"}'
# Need pending|matched|delivering|completed|cancelled (cancel releases its matches)
curl -X POST http://127.0.0.1:8909/api/demands/d-000002/status -H 'content-type: application/json' -d '{"status":"cancelled"}'
# Offer active|cancelled (cancel releases its matches)
curl -X POST http://127.0.0.1:8909/api/supplies/s-000008/status -H 'content-type: application/json' -d '{"status":"cancelled"}'

# Reset to the synthetic demo dataset (clears all current records)
curl -X POST http://127.0.0.1:8909/api/demo/reset -H 'content-type: application/json' -d '{}'
```

## Data and persistence

- State lives in `data/state.json` (directory overridable via `DISPATCH_DATA_DIR`); writes are atomic (temp file in the same directory + fsync + rename) and the filename is fixed — no user-controlled path reaches the filesystem (traversal-safe)
- Caps: 5,000 records each for needs / offers / matches, 256 KB request bodies, field-length and quantity-range (0, 1,000,000] validation
- Raw contact details exist only in the local JSON file; the API returns masked values only. `data/` is git-ignored and never committed
- Port overridable via `PORT` (default 8909), still bound to `127.0.0.1` only

## Build and run

```bash
cargo build --release
./target/release/taiwan-disaster-dispatch
# open http://127.0.0.1:8909
cargo test   # match deduction / cancel restore, suggestion scoring, stats gap, contact masking
```

## systemd socket activation (idle auto-stop)

The program supports systemd socket activation with no extra dependencies: `taiwan-disaster-dispatch.socket` keeps listening on `127.0.0.1:8909` and the first connection wakes the service (listening socket passed as fd 3; the program detects `LISTEN_FDS`). After `IDLE_TIMEOUT_SECS` idle seconds (600 in the unit, 0 disables) it exits 0 and the socket re-activates it on the next connection. Running the binary directly binds normally. Example units are in [`systemd/`](systemd/) (paths follow the author's machine; adjust ExecStart / WorkingDirectory after copying):

```bash
cp systemd/taiwan-disaster-dispatch.service systemd/taiwan-disaster-dispatch.socket ~/.config/systemd/user/
systemctl --user daemon-reload
systemctl --user disable --now taiwan-disaster-dispatch.service   # do not enable the service
systemctl --user enable --now taiwan-disaster-dispatch.socket     # enable only the socket
curl http://127.0.0.1:8909/                                      # first connection wakes it
```

## Memory allocator

The global allocator is [mimalloc](https://github.com/microsoft/mimalloc) (feature `mimalloc`, on by default); `cargo build --release --no-default-features` falls back to the system allocator. For small services, `MIMALLOC_ARENA_EAGER_COMMIT=0 MIMALLOC_PURGE_DELAY=0` lowers idle RSS (already set in the example unit).

## Limitations

- **Unofficial tool**: it does not replace 119 / 110 or disaster response centers; match suggestions are decision support only — verify need authenticity and offer availability before confirming
- Bound to `127.0.0.1` with **no login or access control**; before any public deployment add a reverse proxy, authentication, authorisation and audit logging, and assess personal-data-law compliance (contact-reveal principle above)
- Map points are county/city centres (multiple needs in one county are slightly offset), not street-address geocoding; precise home addresses are not collected
- Live cameras are links to the source sites only (tw.live/wra, tw.live); this project does not embed, relay or store video. Availability and content are governed by the source sites, and a missing or unreadable feed does not mean an area is safe
- Cross-unit quantity totals are indicative only; match scoring is a heuristic (item similarity / region / quantity / arrival time), not an optimiser
- Single-host JSON persistence suits small-scale dispatch; for large scale or concurrent editors, move to a database with transactions
- Demo records are synthetic; for real use, reset and enter real data, or back up and remove `data/state.json` to start empty

<!-- related-projects -->
## Telegram query & push example

[`telegram/`](telegram/) contains a standard-library Python bot example: read-only `/stats`, `/demands`, `/supplies`, `/urgent` queries plus new-need subscription pushes. Token via environment only, chat-ID allow-list; see [telegram/README.md](telegram/README.md).

## AI Agent / Skill / MCP

AI Agent 使用說明見 [SKILL.md](SKILL.md)（用途、觸發時機、端點表、curl 範例、限制與安全）；完整 API 說明見 [docs/API.md](docs/API.md)；MCP 調用方式（本 repo 未內建 MCP server，以 HTTP 呼叫或通用 wrapper 映射）見 [mcp/README.md](mcp/README.md)。服務本機位址 `http://127.0.0.1:8909`，呼叫前先 `curl http://127.0.0.1:8909/api/health`。

For AI agents: see [SKILL.md](SKILL.md), [docs/API.md](docs/API.md), and [mcp/README.md](mcp/README.md) (no built-in MCP server; call the local HTTP API at `http://127.0.0.1:8909` or map it with a generic wrapper).

## 相關專案 / Related projects

- 台灣水資源開放系列入口 / Taiwan Water Open Series portal: https://github.com/thorughbred78ai-svg/taiwan-water-open-series
- 全部公開專案 / All public projects: https://github.com/thorughbred78ai-svg?tab=repositories
- 創作者 / Creator: HHHuang（MIT License）

## 地圖引擎 / Map engine

- 繁體中文：互動地圖使用 MapLibre GL JS 4.7.1 與 OpenFreeMap 向量圖磚（OpenStreetMap 資料）；NLSC 臺灣通用電子地圖與 WMS 疊圖仍可切換。縮放、拖曳、popup 與搜尋行為維持不變；無資料或無法判讀時不標示安全。
- English: Interactive maps use MapLibre GL JS 4.7.1 with OpenFreeMap vector tiles (OpenStreetMap data); NLSC e-Map raster and WMS overlays remain switchable. Zoom, pan, popups and search are preserved; missing or cannot-judge data is never shown as safe.

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

---

## Offline behaviour / 離線行為

- 繁體中文：本機服務可離線啟動，但前端 CDN 資源與地圖圖磚需連網，離線時地圖可能空白、部分前端功能不可用；上游即時資料亦需連線至官方來源，斷網或來源失敗時資料無法更新、可能缺漏或過期，不得視為即時狀態或安全結論（無法判讀不等於安全）。本套未提供 service worker 離線快取。
- English: The local service starts offline, but CDN assets and map tiles need connectivity, so offline the map may be blank and some front-end features unavailable; upstream realtime data also requires reaching the official sources, and when the network or a source fails the data cannot update and may be missing or stale — never treat it as live state or a safety conclusion (cannot-judge is not safe). No service-worker offline cache is provided.

## 日夜主題／六語／本機 AI（批次 B）/ Theme, six languages, local AI

- Primer+Linear 日間／夜間切換（hh-theme-v1，附加 CSS/JS，不改原操作；地圖圖磚/canvas/狀態色維持原色，深色非全頁）。
- 六語 UI（繁中/English/日本語/한국어/Français/Deutsch，`?lang=ja|ko|fr|de`）：部分翻譯，僅主要文案，未譯處維持繁中/英文並於 UI 標示。
- 本機 AI：摘要/分類/問答/異常偵測/報告草稿，Ollama qwen 優先、信心<0.80或複雜才升級雲端（機密永不升級、無雲端金鑰 cannot_judge、高風險人工確認、負載與 90°C 溫度降載/延後、啟停閘門）。詳見 [docs/AI.md](docs/AI.md)。
- 證據：`GET /api/evidence`，未記錄逐筆來源為 cannot_judge，不代表安全。PMTiles：`GET /api/pmtiles` 目前 cannot_judge（writer 已納入、collection 未接線，絕不回空檔）。
- 離線行為見上方離線小節；主題/六語/AI 卡為本機附加資源，AI 推論需本機 Ollama，雲端升級需操作者自備金鑰（mode 600，勿入 repo）。
- 截圖缺口：`docs/screenshot.png` 為改版前畫面（未含日夜切換與 AI 卡），待實機重拍，未偽造新圖。

## Demo / 示範

- [Demo guide / 示範文件](docs/DEMO.md) — local trial, screenshot, honest hosted-demo status. 本機試用、截圖與託管 demo 誠實狀態。
