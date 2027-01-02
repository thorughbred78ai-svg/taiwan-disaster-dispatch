# Demo / 示範

![Screenshot](screenshot.png)

## What to try / 試什麼

dispatch plan and flood emergency-team workflow / 調度計畫與水患應變小組.

## Run locally / 本機執行

```sh
cargo run --release
# then open http://127.0.0.1:8909/
```

On the homepage, use the bilingual **New feature entry** card: edit the synthetic example JSON and press **Run**. GET features provide a direct link. No manual API call is needed.

首頁上方有雙語「新增功能入口」卡：修改合成示範 JSON 後按「執行 / Run」即可，GET 功能提供直接連結，不必手動呼叫 API。

## Honest status / 誠實狀態

- **Hosted demo: none verified.** This guide is for local trial only; no online demo link is claimed.
  託管 demo：未驗證。本文件僅供本機試用，不宣稱有線上 demo。
- Example inputs are **synthetic**. Do not paste confidential or personal data.
  範例輸入為合成資料，勿貼上機密或個資。
- `cannot_judge` means the input/data is insufficient — **it does not mean safe**.
  `cannot_judge` 表示輸入或資料不足，**不代表安全**。
- Output is decision support only and needs professional/human final judgment; it is not an official warning, order, or certification.
  輸出僅供決策支援，須經專業／人工最終判斷；不是官方警戒、命令或認證。
- Most services bind `127.0.0.1` with no login. Add authentication and a permission review before any external deployment.
  多數服務僅綁 `127.0.0.1` 且無登入；對外部署前須加認證與權限審查。

# Synthetic Typhoon Exercise / 合成颱風演練

End-to-end chain: sensor → AI flood forecast → impact → phase → tasks.
All data synthetic; not an official system, does not replace 119/EOC.

1. Sensor/forecast (taiwan-flood-impact): POST /api/ai-flood/forecast
   `{"rain_mm":[0,10,30,50,30,10],"channel_capacity_m3s":5,
     "villages":[{"name":"範例里","population":1000,"address_points":300,"depth_factor":1.0}]}`
   → peak discharge, depth scenario, affected population estimate.
2. Event: map forecast to CAP fields (severity Severe, urgency Expected,
   certainty Likely, affected_population from step 1, depth_m, confidence).
3. Response: POST /api/response/from-event with that event
   → phase (response/preparedness/watch/normal), task draft
   (通報/調度/疏散/收容/復原), human-approval gate, audit hash.
4. CAP XML: GET /api/response/cap-example for format reference.
5. Human approves (human_approved=true) before any real notification.

Exercise result (2027-01-02, synthetic): Severe + depth 0.6m +
affected 2000 + confidence 0.9 → phase=response, tasks drafted,
approval pending. See docs/DISTRICT-EOC.md for district scenario.
