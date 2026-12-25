# MCP 調用說明 / MCP Invocation — taiwan-disaster-dispatch

台灣災害統一調度媒合平台 / Taiwan Disaster Unified Dispatch & Matching Platform · Creator: HHHuang · MIT

## 現況（誠實標示）/ Current state

**本 repo 未內建 MCP server**，也未發布 MCP 套件。服務本體是本機 HTTP（Rust axum，`http://127.0.0.1:8909`）；AI Agent 目前應直接以 HTTP/curl 呼叫（見 [../SKILL.md](../SKILL.md) 與 [../docs/API.md](../docs/API.md)）。若你的 MCP host 需要 tool 介面，可用任一通用 HTTP-to-MCP wrapper 把下表端點逐一映射為 tool；映射是呼叫端設定，不是本 repo 提供的程式。

**This repo does not ship an MCP server.** Call the local HTTP API directly, or map the endpoints below to tools with a generic HTTP-to-MCP wrapper on the caller side.

## 建議 tool 映射 / Suggested tool mapping

| Tool 名稱（建議） | 對應 HTTP | 用途 |
|---|---|---|
| `taiwan_disaster_dispatch_get_api_health` | GET `/api/health` | 健康檢查（含筆數） |
| `taiwan_disaster_dispatch_get_api_counties` | GET `/api/counties` | 縣市代碼表 |
| `taiwan_disaster_dispatch_get_api_demands` | GET `/api/demands` | 需求清單（聯絡方式遮蔽） |
| `taiwan_disaster_dispatch_post_api_demands` | POST `/api/demands` | 發布需求（寫入持久化） |
| `taiwan_disaster_dispatch_post_api_demands_id_status` | POST `/api/demands/{id}/status` | 需求狀態更新 |
| `taiwan_disaster_dispatch_get_api_supplies` | GET `/api/supplies` | 供給清單（聯絡方式遮蔽） |
| `taiwan_disaster_dispatch_post_api_supplies` | POST `/api/supplies` | 登記供給（寫入持久化） |
| `taiwan_disaster_dispatch_post_api_supplies_id_status` | POST `/api/supplies/{id}/status` | 供給狀態更新 |
| `taiwan_disaster_dispatch_get_api_suggestions` | GET `/api/suggestions` | 建議媒合（全部未結需求，或?demand_id=指定） |
| `taiwan_disaster_dispatch_get_api_matches` | GET `/api/matches` | 媒合清單 |
| `taiwan_disaster_dispatch_post_api_matches` | POST `/api/matches` | 確認媒合（扣減需求剩餘與供給可用；類別須相同、不可超額） |
| `taiwan_disaster_dispatch_post_api_matches_id_status` | POST `/api/matches/{id}/status` | 媒合狀態更新 |
| `taiwan_disaster_dispatch_get_api_stats` | GET `/api/stats` | 缺口/彙總統計 |
| `taiwan_disaster_dispatch_post_api_demo_reset` | POST `/api/demo/reset` | 重設為合成示範資料（清除全部紀錄） |

## Wrapper 設定要點 / Wrapper configuration notes

- Base URL 固定 `http://127.0.0.1:8909`；先以 `GET /api/health` 健康檢查，服務未啟動時回報錯誤，不要回傳假造資料。
- Tool 的 input schema 直接採 [../docs/API.md](../docs/API.md) 表格的「輸入」欄；輸出原樣回傳 JSON/CSV/GeoJSON，錯誤時回傳 HTTP 狀態碼與錯誤訊息。
- 寫入型端點（POST/PUT）若有覆寫或持久化效果，wrapper 應標示為需確認操作，不要自動重試。
- 金鑰類參數（如有）只能由使用者當次提供或經環境變數注入 wrapper，**不得**寫入 wrapper 設定檔後 commit、不得寫入本 repo 任何檔案；文件與範例一律佔位符。
- 服務僅綁 127.0.0.1；wrapper 與服務應在同一台機器，不要為了遠端 MCP 把服務改綁公網位址。

## 設定範例 / Configuration example（通用 wrapper 概念示意，非本 repo 提供的程式）

```json
{
  "mcpServers": {
    "taiwan-disaster-dispatch": {
      "command": "<your-http-to-mcp-wrapper>",
      "args": ["--base-url", "http://127.0.0.1:8909"],
      "env": {}
    }
  }
}
```

實際欄位依你使用的 MCP host / wrapper 文件為準；重點是 base URL 指向本機服務且不內嵌任何金鑰。

## 直接呼叫範例 / Direct call examples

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

## 限制 / Limitations

- 非官方工具：不取代119/110與災害應變中心；媒合建議僅供調度人員參考，確認前請人工核實需求真實性與供給可用性。
- 僅綁127.0.0.1、無登入與權限控管；對外部署前必須自行加反向代理、登入、存取控制與稽核，並評估個資法遵循。
- 地圖需求點為縣市中心座標（同縣市多筆略為偏移），非實際地址定位；不蒐集精確住址。
- 數量加總跨單位僅供概覽；媒合評分是啟發式（品項相似度/區域/數量/到達時間），非最佳化求解。
- 單機JSON持久化，適合小規模調度；示範資料為合成情境，正式使用前請重設或備份後清空。
