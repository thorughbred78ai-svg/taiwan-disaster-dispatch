# API 說明 / API Reference — taiwan-disaster-dispatch

台灣災害統一調度媒合平台 / Taiwan Disaster Unified Dispatch & Matching Platform · Creator: HHHuang · MIT

Base URL: `http://127.0.0.1:8909`（僅綁 127.0.0.1、無登入、無需 Authorization header；個別端點的金鑰需求見下表與限制）

災害需求/供給登記、建議媒合、確認媒合扣減數量、狀態流轉與缺口統計；合成示範資料可重設。Needs/offers registration, suggested matching, match confirmation with quantity deduction, status flow and gap statistics.

## 啟動 / Run

```bash
cargo run --release   # http://127.0.0.1:8909
curl http://127.0.0.1:8909/api/health
```

環境變數 / Environment: `PORT`（預設8909）、`IDLE_TIMEOUT_SECS`（預設600，0停用）、`DISPATCH_DATA_DIR`（預設`data`，存檔`state.json`）。

## 端點 / Endpoints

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

## 輸入輸出 / Input & output

county為代碼（先GET /api/counties查）；quantity為數值、unit為單位字串，媒合時兩邊單位/類別須一致。聯絡方式（contact）在清單回應中遮蔽。請求body上限256KiB。錯誤回4xx JSON {error}。所有POST皆寫入DISPATCH_DATA_DIR/state.json持久化；demo/reset會清除全部紀錄。

## 錯誤處理 / Errors

參數不合法時回 4xx 與 JSON 錯誤訊息（部分端點為中英雙語 `{error,error_zh}`）；上游資料抓取失敗時，具快取的端點回舊快取並標示 `stale`，無快取時回 502 類錯誤。Agent 應把錯誤原文與狀態碼回報使用者，不要以猜測值替代。On error, report the status code and message verbatim; do not substitute guessed values.

## 限制與安全 / Limitations & safety

- 非官方工具：不取代119/110與災害應變中心；媒合建議僅供調度人員參考，確認前請人工核實需求真實性與供給可用性。
- 僅綁127.0.0.1、無登入與權限控管；對外部署前必須自行加反向代理、登入、存取控制與稽核，並評估個資法遵循。
- 地圖需求點為縣市中心座標（同縣市多筆略為偏移），非實際地址定位；不蒐集精確住址。
- 數量加總跨單位僅供概覽；媒合評分是啟發式（品項相似度/區域/數量/到達時間），非最佳化求解。
- 單機JSON持久化，適合小規模調度；示範資料為合成情境，正式使用前請重設或備份後清空。

- 僅綁127.0.0.1、免金鑰、無外部請求。寫入型端點會改變調度狀態，Agent須經使用者確認後才呼叫，尤其demo/reset（全清）與狀態取消（釋放媒合）；聯絡方式屬個資，勿寫入文件或commit。
- 金鑰/token 不得寫入 repo 或文件；範例一律佔位符。Never write keys/tokens into the repo or docs.

## 日夜主題／六語／本機 AI（批次 B）/ Theme, six languages, local AI

- Primer+Linear 日間／夜間切換（hh-theme-v1，附加 CSS/JS，不改原操作；地圖圖磚/canvas/狀態色維持原色，深色非全頁）。
- 六語 UI（繁中/English/日本語/한국어/Français/Deutsch，`?lang=ja|ko|fr|de`）：部分翻譯，僅主要文案，未譯處維持繁中/英文並於 UI 標示。
- 本機 AI：摘要/分類/問答/異常偵測/報告草稿，Ollama qwen 優先、信心<0.80或複雜才升級雲端（機密永不升級、無雲端金鑰 cannot_judge、高風險人工確認、負載與 90°C 溫度降載/延後、啟停閘門）。詳見 [docs/AI.md](docs/AI.md)。
- 證據：`GET /api/evidence`，未記錄逐筆來源為 cannot_judge，不代表安全。PMTiles：`GET /api/pmtiles` 目前 cannot_judge（writer 已納入、collection 未接線，絕不回空檔）。
- 離線行為見上方離線小節；主題/六語/AI 卡為本機附加資源，AI 推論需本機 Ollama，雲端升級需操作者自備金鑰（mode 600，勿入 repo）。
- 截圖缺口：`docs/screenshot.png` 為改版前畫面（未含日夜切換與 AI 卡），待實機重拍，未偽造新圖。
