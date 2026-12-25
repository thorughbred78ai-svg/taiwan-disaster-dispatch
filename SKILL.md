---
name: taiwan-disaster-dispatch
description: "災害需求/供給登記、建議媒合、確認媒合扣減數量、狀態流轉與缺口統計；合成示範資料可重設。Needs/offers registration, suggested matching, match confirmation with quantity deduction, status flow and gap statistics. 使用者要登記災害需求或物資/人力供給、查建議媒合、確認媒合、更新調度狀態或看缺口統計時。Use for disaster needs/offers, matching suggestions and dispatch status updates."
---

# 台灣災害統一調度媒合平台（taiwan-disaster-dispatch）

**Taiwan Disaster Unified Dispatch & Matching Platform** · Creator: HHHuang · License: MIT · Repo: https://github.com/thorughbred78ai-svg/taiwan-disaster-dispatch

## 用途與觸發時機 / Purpose & when to use

災害需求/供給登記、建議媒合、確認媒合扣減數量、狀態流轉與缺口統計；合成示範資料可重設。Needs/offers registration, suggested matching, match confirmation with quantity deduction, status flow and gap statistics.

觸發：使用者要登記災害需求或物資/人力供給、查建議媒合、確認媒合、更新調度狀態或看缺口統計時。Use for disaster needs/offers, matching suggestions and dispatch status updates.

## 安裝與啟動 / Install & run

```bash
git clone https://github.com/thorughbred78ai-svg/taiwan-disaster-dispatch.git
cd taiwan-disaster-dispatch
cargo run --release   # http://127.0.0.1:8909（binary名稱 taiwan-disaster-dispatch）
# 或下載 GitHub Releases 的 Linux x86_64 binary 直接執行（若該 repo 有 release）
curl http://127.0.0.1:8909/api/health   # 先確認服務已啟動
```

環境變數 / Environment: `PORT`（預設8909）、`IDLE_TIMEOUT_SECS`（預設600，0停用）、`DISPATCH_DATA_DIR`（預設`data`，存檔`state.json`）。
另有 `systemd/` socket activation 單位（127.0.0.1:8909、閒置600秒自動停）可供本機常駐喚醒。

服務僅綁 `127.0.0.1:8909`、無登入、無需 Authorization header。Agent 呼叫前先打健康檢查；連不上時先啟動服務（或確認 socket activation），不要假造結果。The service binds localhost only; health-check before calling and never fabricate results if it is down.

## API 端點 / API endpoints

完整說明見 [docs/API.md](docs/API.md)；MCP 包裝方式見 [mcp/README.md](mcp/README.md)（本 repo 未內建 MCP server，以 HTTP 呼叫為準）。

| 方法 Method | 路徑 Path | 說明 Description | 輸入 Input | 輸出 Output |
|---|---|---|---|---|
| GET | `/` | 網頁介面 Web UI | - | HTML |
| GET | `/api/health` | 健康檢查（含筆數） | - | JSON {status,service,version,demands,supplies,matches} |
| GET | `/api/counties` | 縣市代碼表 | - | JSON {counties[{code,zh,en,region,lat,lng}]} |
| GET | `/api/demands` | 需求清單（聯絡方式遮蔽） | - | JSON {demands[]} |
| POST | `/api/demands` | 發布需求（寫入持久化） | {county(代碼),category:manpower|goods|equipment,item,quantity,unit,urgency:critical|high|medium|low,township?,area?,contact_name?,contact?,note?} | JSON 新增需求（含id） |
| POST | `/api/demands/{id}/status` | 需求狀態更新 | {status:pending|matched|delivering|completed|cancelled}（取消釋放其媒合） | JSON 更新後需求 |
| GET | `/api/supplies` | 供給清單（聯絡方式遮蔽） | - | JSON {supplies[]} |
| POST | `/api/supplies` | 登記供給（寫入持久化） | {provider_type:central|local|ngo|public,provider_name,county,category,item,quantity,unit,township?,eta_hours?,eta_note?,contact_name?,contact?,note?} | JSON 新增供給（含id） |
| POST | `/api/supplies/{id}/status` | 供給狀態更新 | {status:active|cancelled}（取消釋放其媒合） | JSON 更新後供給 |
| GET | `/api/suggestions` | 建議媒合（全部未結需求，或?demand_id=指定） | query demand_id? | JSON {suggestions[{demand,candidates[{demand_id,supply_id,score,item_similarity,same_county,suggested_quantity,supply}]}]} |
| GET | `/api/matches` | 媒合清單 | - | JSON {matches[]} |
| POST | `/api/matches` | 確認媒合（扣減需求剩餘與供給可用；類別須相同、不可超額） | {demand_id,supply_id,quantity,note?} | JSON {match,demand,supply} |
| POST | `/api/matches/{id}/status` | 媒合狀態更新 | {status:matched|delivering|completed|cancelled}（取消自動歸還數量） | JSON {match,demand,...} |
| GET | `/api/stats` | 缺口/彙總統計 | - | JSON 統計物件 |
| POST | `/api/demo/reset` | 重設為合成示範資料（清除全部紀錄） | {} | JSON {ok,demands,supplies,note} |

## curl 範例 / Examples

```bash
curl http://127.0.0.1:8909/api/health
curl http://127.0.0.1:8909/api/counties
curl http://127.0.0.1:8909/api/suggestions
curl http://127.0.0.1:8909/api/stats
# 以下為寫入操作，執行前須經使用者確認
curl -X POST http://127.0.0.1:8909/api/demands -H 'content-type: application/json' \
  -d '{"county":"hualien","township":"光復鄉","category":"goods","item":"飲用水 600ml","quantity":5000,"unit":"瓶","urgency":"critical"}'
curl -X POST http://127.0.0.1:8909/api/matches -H 'content-type: application/json' \
  -d '{"demand_id":"d-000002","supply_id":"s-000008","quantity":3000}'
```

## 輸入輸出 / Input & output notes

county為代碼（先GET /api/counties查）；quantity為數值、unit為單位字串，媒合時兩邊單位/類別須一致。聯絡方式（contact）在清單回應中遮蔽。請求body上限256KiB。錯誤回4xx JSON {error}。所有POST皆寫入DISPATCH_DATA_DIR/state.json持久化；demo/reset會清除全部紀錄。

## 限制 / Limitations

- 非官方工具：不取代119/110與災害應變中心；媒合建議僅供調度人員參考，確認前請人工核實需求真實性與供給可用性。
- 僅綁127.0.0.1、無登入與權限控管；對外部署前必須自行加反向代理、登入、存取控制與稽核，並評估個資法遵循。
- 地圖需求點為縣市中心座標（同縣市多筆略為偏移），非實際地址定位；不蒐集精確住址。
- 數量加總跨單位僅供概覽；媒合評分是啟發式（品項相似度/區域/數量/到達時間），非最佳化求解。
- 單機JSON持久化，適合小規模調度；示範資料為合成情境，正式使用前請重設或備份後清空。

## 安全 / Safety

僅綁127.0.0.1、免金鑰、無外部請求。寫入型端點會改變調度狀態，Agent須經使用者確認後才呼叫，尤其demo/reset（全清）與狀態取消（釋放媒合）；聯絡方式屬個資，勿寫入文件或commit。

- 不要把任何金鑰/token 寫入本檔、README、程式碼或 commit；需要金鑰時用環境變數或單次請求帶入，範例一律佔位符。Never commit keys/tokens; use environment variables or per-request fields with placeholders in docs.
- 本工具為輔助參考，AI 產出須經使用者專業判斷，不得作為行政處分/正式判定之唯一依據。AI output requires professional human judgment and must not be the sole basis for official decisions.

## 雙語摘要 / Bilingual summary

- 繁體中文：台灣災害統一調度媒合平台，本機 Rust axum 服務（`http://127.0.0.1:8909`），端點與限制如上表；先健康檢查、再呼叫、結果附限制說明。
- English: Taiwan Disaster Unified Dispatch & Matching Platform, a local Rust axum service at `http://127.0.0.1:8909`. Health-check first, call the endpoints above, and report results together with the stated limitations.
