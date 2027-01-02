# District EOC Scenario Pack / 區公所應變中心情境包

## Positioning / 定位
Decision-support planning aid only. Command authority remains with the
district chief （區長） and the official EOC chain; this software issues
no orders and does not replace 119/EOC. AI output requires objective
professional final judgment (Taiwan government generative-AI guidelines,
2023-08-31): no confidential/personal data into generative AI, unverified
output is never the sole basis for administrative action, AI assistance
is disclosed, cybersecurity/personal-data/copyright rules apply.
決策支援工具，命令權責在區長與官方應變體系；AI 輸出須專業最終判斷。

## Roles / 角色分工 (example, no real roster in public repo)
- 指揮官 Commander: phase decisions, approval gate holder.
- 作業 Operations: dispatch/evacuation drafts, resource tracking.
- 通報 Communications: CAP-format drafts, public information (human-approved).
- 後勤 Logistics: shelters, equipment, supplies.
Permissions concept aligns with GeoSecure gateway (role-scoped keys,
audit hash chain); public edition contains no real names/rosters.

## District data pack format / 轄區資料包格式
JSON files maintained locally by the district office; personal-data
fields are filled on-premise only and never committed to public repos.
```json
{"villages":[{"name":"範例里","population":1000,"boundary_ref":"local-file"}],
 "shelters":[{"name":"範例收容處所","capacity":200,"address":"local-only"}],
 "equipment":[{"type":"pump","count":2,"location":"local-only"}]}
```
Contact names/phones: local-only fields, excluded from public examples.

## 6-hour synthetic typhoon exercise / 區級演練劇本
- T+0h 開設： watch phase, open EOC, verify data pack and comms.
- T+1h 分期： forecast update → preparedness, draft notifications.
- T+2h 調度： response phase, pumps/teams dispatch draft, approval gate.
- T+3h 收容： shelter capacity estimate vs affected population.
- T+5h 復原： damage survey tasks, audit hash review.
- T+6h 撤除： stand-down criteria check, after-action notes.

## Deployment / 部署
Single binary (`target/release/taiwan-disaster-dispatch`, PORT env),
Docker one-command run, or offline edge node (Termux/Raspberry Pi class)
with synthetic/local data pack; no cloud dependency, secrets stay local
(mode 600), bind loopback by default.
