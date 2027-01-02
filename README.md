# Taiwan Public-Works Doc Check — Catch missing chapters before review

> **Pain point:** Public-works documents fail review on completeness and citations. This checker validates chapters, regulation references, common deficiencies and numeric consistency.

[English](#english) | [繁體中文](#zh-tw)

**One-line install:** `git clone https://github.com/thorughbred78ai-svg/taiwan-public-works-doc-check && cd taiwan-public-works-doc-check && cargo run --release → http://127.0.0.1:8918`

![screenshot](docs/screenshot.png)

**Ecosystem:** [Taiwan GIS AI](https://github.com/thorughbred78ai-svg/taiwan-gis-ai) · [Gov Data MCP](https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp) · [Showcase](https://thorughbred78ai-svg.github.io/)

---

<a id="zh-tw"></a>

# 台灣公共工程文件檢核平台（taiwan-public-works-doc-check）

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-public-works-doc-check)](https://github.com/thorughbred78ai-svg/taiwan-public-works-doc-check/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![主畫面截圖 Screenshot](docs/screenshot.png)

**一行啟動 / Quick start：** `git clone https://github.com/thorughbred78ai-svg/taiwan-public-works-doc-check.git && cd taiwan-public-works-doc-check && cargo run --release`，然後開啟 <http://127.0.0.1:8918>。預編譯 binary（Linux x86_64）見 [Releases](https://github.com/thorughbred78ai-svg/taiwan-public-works-doc-check/releases)。

創作者：HHHuang。授權：MIT（見 LICENSE）。**非官方工具，與任何機關無隸屬關係；檢核為輔助工具，不取代機關審查或技師簽證；法規以官網最新版為準。**

Rust axum 單一服務（綁 `127.0.0.1:8918`，前端內嵌 binary、無外部函式庫/CDN、離線可用、免金鑰）：

- **文件檢核**：貼上或上傳文字檔（.txt/.md/.csv，瀏覽器讀取後送本機檢核），文件僅在記憶體檢核、**不儲存**；疑似個資（身分證字號/手機/Email）僅計數遮罩、不回傳原值，公開前請捨棄
- **文件類型與章節完整性**（v1.1.0 共 10 種）：品質計畫（整體）、監造計畫、施工計畫／施工進度、估驗計價／請款文件、出流管制計畫書、**查核缺失改善報告、工程施工查核紀錄／查核報告、全民督工案件處理／回復文件、文件紀錄／檔案清冊**、一般計畫書；逐章節標示有/缺與完整度百分比
- **法規引用檢核**：依文件類型列預期引用（政府採購法、公共工程施工品質管理作業要點、工程採購契約範本、水利法、出流管制辦法、工程施工查核小組組織準則／作業辦法、全民督工、檔案法等），未引用警告；引用政府採購法未標條號（第63／70／70-1／101-103條）另行提醒；不重製法規內容，附官方來源連結
- **品質管理制度檢核（v1.1.0）**：品質／監造計畫 PDCA 管理循環完整性（計畫-執行-查核-改善閉環）、三級品管權責對應（第一級廠商品管／第二級監造查證／第三級查核小組查核）；查核成績等第一致性（90優／80甲／70乙／未滿70丙）、丙等處置提及、品質缺失懲罰性違約金逾契約20%上限提醒（範本預設，個案以契約為準）；缺失改善逾期（完成日晚於改善期限）、逾期原因、改善完成日期缺漏；全民督工現場勘查3天／一般案件改善7天輔助門檻（以主管機關規定為準）；檔案銷毀核准程序
- **概念摘要庫（v1.1.0）**：三級品管、PDCA戴明循環、ISO 9000品質定義概念、採購法品管條文、不預先通知查核、缺失改善逾期、懲罰性違約金、全民督工、檔案管理等 9 項公開法規概念摘要（自撰摘要、不複製教材或法規原文），每項附工程會官網／全國法規資料庫來源連結，`GET /api/rules` 的 `concepts` 亦可取得
- **常見缺失**：未填佔位符（待補/TBD/___）、缺目錄、缺版次/製作日期、缺簽名/核章/簽證欄、重複章節標題、空章節、疑似個資
- **數值一致性**：同標籤金額不一致（契約/累計估驗/本期估驗/總金額，支援萬元/億元）、累計或本期估驗超契約金額、保留款與本期估驗 5% 對照（契約比例不同請註明）、實際進度落後預定進度、占比合計不等於 100%、百分比超出 0–100、日期不存在（西元/民國）、竣工早於開工、工期與日期相差不一致、`a x b = c` 乘法驗算
- **檢核規則庫**：各文件類型章節、依據說明、概念摘要與官方來源連結（工程會、法務部全國法規資料庫、水利署），連結於 2026-12-25 實測 HTTP 200（見下表，v1.1.0 擴充至 15 項）
- **報告匯出**：CSV 匯出（UTF-8 BOM，Excel 可開）、瀏覽器列印報告；分數＝100 − 錯誤×8 − 警告×3（下限 0）
- **合成範例驗證**：內建範例含刻意植入缺失（品質計畫：缺 2 章節、佔位符、累計估驗超契約、保留款不一致、進度落後、無效日期、工期不一致、乘法不一致、三級品管未完整對應、未標採購法條號；查核缺失改善報告：缺 3 章節、改善逾期、未標採購法條號、懲罰性違約金超上限、逾期未說明原因），無個資；`cargo test` 12 項斷言檢核代碼
- **雙語介面**：繁體中文 / English 即時切換（字典式 i18n、localStorage），含檢核訊息、規則庫與 CSV；英文模式介面 CJK 殘留 0（Playwright 驗證）
- **部署**：systemd user socket activation（`systemd/`，127.0.0.1:8918）+ 閒置 600 秒自動退出（`IDLE_TIMEOUT_SECS=0` 停用）；mimalloc 為 default feature（`--no-default-features` 還原系統 allocator），建議環境 `MIMALLOC_ARENA_EAGER_COMMIT=0 MIMALLOC_PURGE_DELAY=0`

## 官方來源（2026-12-25 實測）

| 來源 | 連結 | 實測 |
|---|---|---|
| 行政院公共工程委員會官網 | <https://www.pcc.gov.tw/> | HTTP 200 |
| 政府採購法第70條（全國法規資料庫） | <https://law.moj.gov.tw/LawClass/LawSingle.aspx?pcode=A0030057&flno=70> | HTTP 200 |
| 工程採購契約範本（工程會 1060406 核定版 PDF，請至官網確認最新版） | <https://www.pcc.gov.tw/downloadFile?fpath=VXBsb2FkLzI5Ny9yZWxmaWxlLzAvNTE3NS9kNTAyOTc4Ny04ZTQxLTRhZDAtYWMyNS05ZjkyYzcyMDFkNGEucGRm&sname=%E5%B7%A5%E7%A8%8B%E6%8E%A1%E8%B3%BC%E5%A5%91%E7%B4%84%E7%AF%84%E6%9C%AC_1060406%E6%A0%B8%E5%AE%9A.pdf> | HTTP 200 |
| 水利法（112-11-29 修正，第83條之7出流管制） | <https://law.moj.gov.tw/LawClass/LawAll.aspx?pcode=J0110001> | HTTP 200 |
| 出流管制計畫書與規劃書審核監督及免辦認定辦法（114-09-03 修正） | <https://law.moj.gov.tw/LawClass/LawAll.aspx?pcode=J0110108> | HTTP 200 |
| 經濟部水利署官網 | <https://www.wra.gov.tw/> | HTTP 200 |
| 政府採購法第63條（全國法規資料庫） | <https://law.moj.gov.tw/LawClass/LawSingle.aspx?PCode=A0030057&flno=63> | HTTP 200 |
| 政府採購法第70條之1（全國法規資料庫） | <https://law.moj.gov.tw/LawClass/LawSingle.aspx?pcode=A0030057&flno=70-1> | HTTP 200 |
| 政府採購法第101條（全國法規資料庫，102/103條於同庫續查） | <https://law.moj.gov.tw/LawClass/LawSingle.aspx?pcode=A0030057&flno=101> | HTTP 200 |
| 政府採購法（工程會官網法規頁） | <https://www.pcc.gov.tw/content/cp.aspx?n=2BE68E5656E06EFA> | HTTP 200 |
| 工程施工查核小組組織準則（工程會官網） | <https://www.pcc.gov.tw/content/index?eid=2871&type=C> | HTTP 200 |
| 工程施工查核小組作業辦法（工程會官網，112-08-09修正） | <https://www.pcc.gov.tw/content/index?eid=2513&type=C> | HTTP 200 |
| 工程施工查核作業參考基準（工程會官網） | <https://www.pcc.gov.tw/content/index?eid=2518&lang=1&type=C> | HTTP 200 |
| 全民監督公共工程管制考核作業要點（工程會官網） | <https://www.pcc.gov.tw/content/index?eid=6584&type=C&lang=1> | HTTP 200 |
| 檔案法（全國法規資料庫） | <https://law.moj.gov.tw/LawClass/LawAll.aspx?media=print&pcode=A0030134> | HTTP 200 |

章節清單整理依據：品質計畫/監造計畫章節依公共工程施工品質管理作業要點與製作綱要（依工程規模縮減）；出流管制章節依水利法第83條之7應包括事項；估驗項目依工程採購契約範本估驗/保留款/預付款扣回/物價調整條款；查核改善/查核紀錄項目依工程施工查核小組組織準則與作業辦法之查核項目及缺失改善追蹤概念；全民督工項目依通報-勘查-改善-回復-列管流程概念；檔案清冊依檔案法與文件紀錄管理概念；施工計畫與一般計畫書為常見章節輔助清單。v1.1.0 概念摘要僅依公開法規概念自撰，未複製任何教材內容。**實際章節、格式與審查標準以契約、圖說、機關規定及官網最新版為準，本工具不假造法規內容。**

## API

- `GET /api/health`、`GET /api/rules`（文件類型/章節/引用/來源/概念摘要）、`GET /api/example?lang=zh|en&doc_type=quality|inspection-improvement`
- `POST /api/check`：`{doc_type, text, lang}` 回傳分數、完整度、章節、引用、發現（雙語訊息）、統計
- `POST /api/export`：同上，回傳檢核報告 CSV

詳見 [docs/API.md](docs/API.md)、[SKILL.md](SKILL.md)、[mcp/README.md](mcp/README.md)（誠實標示：未內建 MCP server）。

## Telegram 查詢與推播範例

[`telegram/`](telegram/) 提供標準函式庫 Python Bot 範例：`/status`、`/types`、`/concepts`、`/sources`、`/examplecheck` 指令查詢與規則變更訂閱推播。token 只走環境變數、chat id 白名單，詳見 [telegram/README.md](telegram/README.md)。

## 限制

- 純文字檢核：PDF/Word 請先轉文字核對；掃描圖、表格版式、圖面內容不在檢核範圍
- 章節以關鍵字比對判斷有/缺，別名未收錄時可能誤判；數值以標籤（如「契約金額：」）擷取，無標籤數值不做一致性比對
- 保留款 5%、進度落後、懲罰性違約金 20% 上限、全民督工 3/7 天、查核等第區間等為輔助門檻，契約或主管機關另有約定者以其為準
- PDCA/三級品管以關鍵字判斷提及與否，文件未用相同詞彙可能誤判；概念摘要為輔助說明，不取代法規原文與機關解釋
- 檢核結果不取代機關審查、監造審查或技師簽證

---

## English

[![License: MIT OR Apache-2.0](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-public-works-doc-check)](https://github.com/thorughbred78ai-svg/taiwan-public-works-doc-check/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![Screenshot](docs/screenshot.png)

**Quick start:** `git clone https://github.com/thorughbred78ai-svg/taiwan-public-works-doc-check.git && cd taiwan-public-works-doc-check && cargo run --release`, then open <http://127.0.0.1:8918>. Prebuilt Linux x86_64 binary: [Releases](https://github.com/thorughbred78ai-svg/taiwan-public-works-doc-check/releases).

Creator: HHHuang. License: MIT OR Apache-2.0 (see LICENSE). **Unofficial tool, not affiliated with any agency. Assistive checker only; it does not replace agency review or licensed-engineer certification. Latest official regulations prevail.**

Single Rust axum service (binds `127.0.0.1:8918`, embedded frontend, no external libraries/CDN, offline-capable, no API key):

- **Document check**: paste text or upload a text file (.txt/.md/.csv, read in the browser, checked locally). Documents are checked in memory only and **never stored**; possible personal data (national ID / mobile / email) is counted and masked, never echoed. Remove it before sharing
- **Document types and chapter completeness** (10 types in v1.1.0): quality plan (overall), supervision plan, construction plan / progress, valuation / payment documents, outflow-control plan, **inspection deficiency improvement report, construction inspection record/report, citizen-supervision case handling/reply, document records/archives inventory**, general plan; per-section present/missing with completeness percentage
- **Regulation-citation check**: expected citations per document type (Government Procurement Act, PCC quality-management guidelines, works contract template, Water Act, outflow-control regulations, inspection-team organization/operation regulations, citizen supervision, Archives Act); missing citations warn, and citing the GPA without an article number (63 / 70 / 70-1 / 101-103) is flagged. Regulation text is not reproduced; official source links are provided
- **Quality-system checks (v1.1.0)**: PDCA cycle completeness for quality/supervision plans (plan-do-check-action loop), three-tier QC responsibility mapping (tier 1 contractor QC / tier 2 supervision verification / tier 3 inspection-team audit); inspection grade consistency (90+ excellent / 80+ A / 70+ B / below 70 C), grade-C disposition mention, quality-deficiency punitive damages over the 20% contract cap (template default; the contract prevails); improvement overdue (completion after deadline), overdue reason, missing completion date; citizen-supervision 3-day site-check / 7-day general-case assistive thresholds (authority rules prevail); archives destruction approval
- **Concept summaries (v1.1.0)**: nine public-regulation concept summaries in our own words (three-tier QC, PDCA/Deming cycle, ISO 9000 quality definition concept, GPA quality articles, unannounced inspection, deficiency overdue, punitive damages, citizen supervision, archives management), each linked to PCC / MOJ Laws Database sources; also in `GET /api/rules` under `concepts`
- **Common deficiencies**: unfilled placeholders (TBD / ___), missing table of contents, missing version/date, missing signature/seal/certification block, duplicate headings, empty sections, possible personal data
- **Numeric consistency**: inconsistent same-label amounts (contract / cumulative / period / total, with ten-thousand and hundred-million units), cumulative or period valuation over contract amount, retainage vs 5% of period valuation (note if the contract rate differs), actual progress lagging planned progress, share percentages not summing to 100%, percentages outside 0-100, invalid dates (AD and ROC years), completion before start, duration vs date-span mismatch, `a x b = c` multiplication checks
- **Rule library**: sections, basis notes, concept summaries and official source links (PCC, MOJ Laws Database, WRA), link-checked HTTP 200 on 2026-12-25 (table above, expanded to 15 sources in v1.1.0)
- **Report export**: CSV export (UTF-8 BOM for Excel) and browser print; score = 100 - errors x 8 - warnings x 3 (floor 0)
- **Synthetic examples**: built-in examples with planted defects (quality plan: 2 missing sections, placeholder, cumulative over contract, retainage mismatch, progress lag, invalid date, duration mismatch, multiplication mismatch, incomplete three-tier mapping, unspecified GPA article; improvement report: 3 missing sections, overdue improvement, unspecified GPA article, penalty over cap, missing overdue reason), no personal data; 12 `cargo test` tests assert the finding codes
- **Bilingual UI**: Traditional Chinese / English instant switch (dictionary i18n, localStorage), including findings, rule library and CSV; English mode has zero CJK residue in the UI (Playwright-verified)
- **Deployment**: systemd user socket activation (`systemd/`, 127.0.0.1:8918) + 600-second idle exit (`IDLE_TIMEOUT_SECS=0` disables); mimalloc is the default feature (`--no-default-features` restores the system allocator), recommended env `MIMALLOC_ARENA_EAGER_COMMIT=0 MIMALLOC_PURGE_DELAY=0`

## Official sources (checked 2026-12-25)

See the table in the Chinese section above; all fifteen links returned HTTP 200 on 2026-12-25. Section lists follow the PCC quality-management guidelines and plan outlines (scale-dependent), Water Act Article 83-7 contents, and the PCC contract template valuation clauses; construction/general lists are assistive common checklists. **Actual sections, formats and review standards follow the contract, drawings, agency rules and the latest official versions. This tool does not fabricate regulation text.**

## API

- `GET /api/health`, `GET /api/rules` (types/sections/citations/sources/concepts), `GET /api/example?lang=zh|en&doc_type=quality|inspection-improvement`
- `POST /api/check`: `{doc_type, text, lang}` returns score, completeness, sections, citations, bilingual findings and stats
- `POST /api/export`: same payload, returns the CSV report

See [docs/API.md](docs/API.md), [SKILL.md](SKILL.md) and [mcp/README.md](mcp/README.md) (honest note: no built-in MCP server).

## Telegram query & push example

[`telegram/`](telegram/) contains a standard-library Python bot example: `/status`, `/types`, `/concepts`, `/sources`, `/examplecheck` queries plus rules-change subscription pushes. Token via environment only, chat-ID allow-list; see [telegram/README.md](telegram/README.md).

## Limitations

- Plain-text checking only: convert PDF/Word to text first; scanned images, table layout and drawings are out of scope
- Sections are keyword-matched; unlisted aliases may false-negative. Numbers are extracted by label (e.g. "Contract amount:"); unlabeled numbers are not cross-checked
- The 5% retainage, progress-lag, 20% penalty-cap, citizen-supervision 3/7-day and grade-band thresholds are assistive; contract/authority terms prevail
- PDCA/three-tier checks are keyword-based and may false-negative on different wording; concept summaries do not replace regulation text or agency interpretation
- Results do not replace agency review, supervision review or engineer certification

## Bind address / 綁定位址

By default the server binds `127.0.0.1` on its default port. Set `PORT` to change the port, or `BIND_ADDR=host:port` to override the full bind address (e.g. `BIND_ADDR=127.0.0.1:9000`). If the address is already in use, the program prints an error and exits non-zero. Binding a non-loopback address exposes the service to your network — do so only intentionally.

預設綁定 `127.0.0.1` 與預設埠。可用 `PORT` 改埠，或以 `BIND_ADDR=host:port` 覆寫完整綁定位址（例如 `BIND_ADDR=127.0.0.1:9000`）。位址已被占用時，程式會印出錯誤並以非零狀態退出。綁定非 loopback 位址會將服務暴露於網路，請僅在有意為之時使用。

## Batch C flagship parity / 旗艦比照改版 (2026-12-31, unreleased / 未發布)

- 日夜主題：Primer 色票 + Linear 字體/圓角/陰影，右下角切換鈕（附加 CSS/JS，
  不改原版面結構與操作），localStorage `hhhuang-theme`，預設跟隨系統。
  Day/night Primer+Linear theme via additive CSS/JS; original layout/operations unchanged.
- 六語 UI（部分翻譯）：繁體中文/English/日本語/한국어/Français/Deutsch，
  僅 AI 狀態卡與主要文案；未譯內容維持繁中/英文並如實標示。README 另有
  ja/ko/fr/de 摘要存根（非全文）。Six-language UI is partial, labelled honestly.
- 本機 AI 狀態卡：`GET /api/ai/status`、`POST /api/ai/start|stop`（僅切換本服務
  AI 閘門，不啟停共用 Ollama）；負載/溫度自動降載（≥85°C 小模型、≥90°C 延後
  推論且不升級雲端）；讀不到負載/溫度 = `cannot_judge`，不代表閒置/安全。
  AI 輸出需專家最終判斷，不取代專業判斷。
- 證據/PMTiles 標示：`GET /api/evidence` 公布證據類別（observed/satellite/
  model/registry/statistics/cannot_judge）；本套非 GIS 圖磚服務，PMTiles 不適用，明示 cannot_judge，不假造。
- 離線行為：本機服務（127.0.0.1:8918）可離線啟動；CDN/圖磚/上游即時資料
  需連網，斷網時可能空白、缺漏或過期，不得視為即時或安全結論
  （cannot_judge ≠ 安全）。未提供 service worker（除非本套另有說明）。
  Offline: local service starts offline; CDN/tiles/upstream data need connectivity.
- 截圖：docs/screenshot.png（本批以本機 headless Chromium 重拍，見 FLAGSHIP-PARITY）。
- 授權/作者：MIT · HHHuang。無密鑰、無個資；金鑰一律由使用者本機填入。
