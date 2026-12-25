# 台灣公共工程文件檢核平台（taiwan-public-works-doc-check）

[繁體中文](#繁體中文) | [English](#english)

## 繁體中文

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-public-works-doc-check)](https://github.com/thorughbred78ai-svg/taiwan-public-works-doc-check/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![主畫面截圖 Screenshot](docs/screenshot.png)

**一行啟動 / Quick start：** `git clone https://github.com/thorughbred78ai-svg/taiwan-public-works-doc-check.git && cd taiwan-public-works-doc-check && cargo run --release`，然後開啟 <http://127.0.0.1:8918>。預編譯 binary（Linux x86_64）見 [Releases](https://github.com/thorughbred78ai-svg/taiwan-public-works-doc-check/releases)。

創作者：HHHuang。授權：MIT（見 LICENSE）。**非官方工具，與任何機關無隸屬關係；檢核為輔助工具，不取代機關審查或技師簽證；法規以官網最新版為準。**

Rust axum 單一服務（綁 `127.0.0.1:8918`，前端內嵌 binary、無外部函式庫/CDN、離線可用、免金鑰）：

- **文件檢核**：貼上或上傳文字檔（.txt/.md/.csv，瀏覽器讀取後送本機檢核），文件僅在記憶體檢核、**不儲存**；疑似個資（身分證字號/手機/Email）僅計數遮罩、不回傳原值，公開前請捨棄
- **文件類型與章節完整性**：品質計畫（整體）、監造計畫、施工計畫／施工進度、估驗計價／請款文件、出流管制計畫書、一般計畫書；逐章節標示有/缺與完整度百分比
- **法規引用檢核**：依文件類型列預期引用（政府採購法、公共工程施工品質管理作業要點、工程採購契約範本、水利法、出流管制辦法等），未引用警告；不重製法規內容，附官方來源連結
- **常見缺失**：未填佔位符（待補/TBD/___）、缺目錄、缺版次/製作日期、缺簽名/核章/簽證欄、重複章節標題、空章節、疑似個資
- **數值一致性**：同標籤金額不一致（契約/累計估驗/本期估驗/總金額，支援萬元/億元）、累計或本期估驗超契約金額、保留款與本期估驗 5% 對照（契約比例不同請註明）、實際進度落後預定進度、占比合計不等於 100%、百分比超出 0–100、日期不存在（西元/民國）、竣工早於開工、工期與日期相差不一致、`a x b = c` 乘法驗算
- **檢核規則庫**：各文件類型章節、依據說明與官方來源連結（工程會、法務部全國法規資料庫、水利署），連結於 2026-12-25 實測 HTTP 200（見下表）
- **報告匯出**：CSV 匯出（UTF-8 BOM，Excel 可開）、瀏覽器列印報告；分數＝100 − 錯誤×8 − 警告×3（下限 0）
- **合成範例驗證**：內建範例含刻意植入缺失（缺 2 章節、佔位符、累計估驗超契約、保留款不一致、進度落後、無效日期、工期不一致、乘法不一致），無個資；`cargo test` 斷言檢核代碼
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

章節清單整理依據：品質計畫/監造計畫章節依公共工程施工品質管理作業要點與製作綱要（依工程規模縮減）；出流管制章節依水利法第83條之7應包括事項；估驗項目依工程採購契約範本估驗/保留款/預付款扣回/物價調整條款；施工計畫與一般計畫書為常見章節輔助清單。**實際章節、格式與審查標準以契約、圖說、機關規定及官網最新版為準，本工具不假造法規內容。**

## API

- `GET /api/health`、`GET /api/rules`（文件類型/章節/引用/來源）、`GET /api/example?lang=zh|en`
- `POST /api/check`：`{doc_type, text, lang}` 回傳分數、完整度、章節、引用、發現（雙語訊息）、統計
- `POST /api/export`：同上，回傳檢核報告 CSV

詳見 [docs/API.md](docs/API.md)、[SKILL.md](SKILL.md)、[mcp/README.md](mcp/README.md)（誠實標示：未內建 MCP server）。

## 限制

- 純文字檢核：PDF/Word 請先轉文字核對；掃描圖、表格版式、圖面內容不在檢核範圍
- 章節以關鍵字比對判斷有/缺，別名未收錄時可能誤判；數值以標籤（如「契約金額：」）擷取，無標籤數值不做一致性比對
- 保留款 5%、進度落後等為輔助門檻，契約另有約定者以契約為準
- 檢核結果不取代機關審查、監造審查或技師簽證

---

## English

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE) [![Release](https://img.shields.io/github/v/release/thorughbred78ai-svg/taiwan-public-works-doc-check)](https://github.com/thorughbred78ai-svg/taiwan-public-works-doc-check/releases) [![Rust](https://img.shields.io/badge/Rust-axum-orange?logo=rust&logoColor=white)](https://www.rust-lang.org/)

![Screenshot](docs/screenshot.png)

**Quick start:** `git clone https://github.com/thorughbred78ai-svg/taiwan-public-works-doc-check.git && cd taiwan-public-works-doc-check && cargo run --release`, then open <http://127.0.0.1:8918>. Prebuilt Linux x86_64 binary: [Releases](https://github.com/thorughbred78ai-svg/taiwan-public-works-doc-check/releases).

Creator: HHHuang. License: MIT (see LICENSE). **Unofficial tool, not affiliated with any agency. Assistive checker only; it does not replace agency review or licensed-engineer certification. Latest official regulations prevail.**

Single Rust axum service (binds `127.0.0.1:8918`, embedded frontend, no external libraries/CDN, offline-capable, no API key):

- **Document check**: paste text or upload a text file (.txt/.md/.csv, read in the browser, checked locally). Documents are checked in memory only and **never stored**; possible personal data (national ID / mobile / email) is counted and masked, never echoed. Remove it before sharing
- **Document types and chapter completeness**: quality plan (overall), supervision plan, construction plan / progress, valuation / payment documents, outflow-control plan, general plan; per-section present/missing with completeness percentage
- **Regulation-citation check**: expected citations per document type (Government Procurement Act, PCC quality-management guidelines, works contract template, Water Act, outflow-control regulations); missing citations warn. Regulation text is not reproduced; official source links are provided
- **Common deficiencies**: unfilled placeholders (TBD / ___), missing table of contents, missing version/date, missing signature/seal/certification block, duplicate headings, empty sections, possible personal data
- **Numeric consistency**: inconsistent same-label amounts (contract / cumulative / period / total, with ten-thousand and hundred-million units), cumulative or period valuation over contract amount, retainage vs 5% of period valuation (note if the contract rate differs), actual progress lagging planned progress, share percentages not summing to 100%, percentages outside 0-100, invalid dates (AD and ROC years), completion before start, duration vs date-span mismatch, `a x b = c` multiplication checks
- **Rule library**: sections, basis notes and official source links (PCC, MOJ Laws Database, WRA), link-checked HTTP 200 on 2026-12-25 (table above)
- **Report export**: CSV export (UTF-8 BOM for Excel) and browser print; score = 100 - errors x 8 - warnings x 3 (floor 0)
- **Synthetic example**: built-in example with planted defects (2 missing sections, placeholder, cumulative over contract, retainage mismatch, progress lag, invalid date, duration mismatch, multiplication mismatch), no personal data; `cargo test` asserts the finding codes
- **Bilingual UI**: Traditional Chinese / English instant switch (dictionary i18n, localStorage), including findings, rule library and CSV; English mode has zero CJK residue in the UI (Playwright-verified)
- **Deployment**: systemd user socket activation (`systemd/`, 127.0.0.1:8918) + 600-second idle exit (`IDLE_TIMEOUT_SECS=0` disables); mimalloc is the default feature (`--no-default-features` restores the system allocator), recommended env `MIMALLOC_ARENA_EAGER_COMMIT=0 MIMALLOC_PURGE_DELAY=0`

## Official sources (checked 2026-12-25)

See the table in the Chinese section above; all six links returned HTTP 200. Section lists follow the PCC quality-management guidelines and plan outlines (scale-dependent), Water Act Article 83-7 contents, and the PCC contract template valuation clauses; construction/general lists are assistive common checklists. **Actual sections, formats and review standards follow the contract, drawings, agency rules and the latest official versions. This tool does not fabricate regulation text.**

## API

- `GET /api/health`, `GET /api/rules`, `GET /api/example?lang=zh|en`
- `POST /api/check`: `{doc_type, text, lang}` returns score, completeness, sections, citations, bilingual findings and stats
- `POST /api/export`: same payload, returns the CSV report

See [docs/API.md](docs/API.md), [SKILL.md](SKILL.md) and [mcp/README.md](mcp/README.md) (honest note: no built-in MCP server).

## Limitations

- Plain-text checking only: convert PDF/Word to text first; scanned images, table layout and drawings are out of scope
- Sections are keyword-matched; unlisted aliases may false-negative. Numbers are extracted by label (e.g. "Contract amount:"); unlabeled numbers are not cross-checked
- The 5% retainage and progress-lag thresholds are assistive; contract terms prevail
- Results do not replace agency review, supervision review or engineer certification
