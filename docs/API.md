# API

Base: `http://127.0.0.1:8918`（本機服務 / local service）

## GET /api/health
`{"status":"ok","service":"taiwan-public-works-doc-check","version":"1.0.0"}`

## GET /api/rules
回傳文件類型（章節、依據、來源 id）、法規引用庫、官方來源（含實測日期與 HTTP 狀態）。
Returns document types (sections, basis, source ids), citation library and official sources (checked date, HTTP status).

## GET /api/example?lang=zh|en
合成範例（品質計畫，含刻意植入缺失，無個資）。
Synthetic example (quality plan with planted defects, no personal data).

## POST /api/check
Request:
```json
{"doc_type": "quality|supervision|construction|valuation|outflow|general",
 "text": "document plain text (max 500000 chars)", "lang": "zh|en"}
```
Response: `score`, `completeness_pct`, `sections[]` (present/missing),
`citations[]`, `findings[]` (`code`, `severity` error|warn|info, `category`,
`message_zh`, `message_en`, `detail`, `line`), `stats`, disclaimers.
Documents are checked in memory only and never stored; possible personal
data is counted/masked, never echoed.

Finding codes: EMPTY_DOCUMENT, MISSING_SECTION, MISSING_CITATION,
NO_CITATIONS, PLACEHOLDER, MISSING_TOC, MISSING_VERSION_DATE,
MISSING_SIGNATURE, DUPLICATE_HEADING, EMPTY_SECTION, POSSIBLE_PII,
AMOUNT_INCONSISTENT, CUMULATIVE_OVER_CONTRACT, PERIOD_OVER_CONTRACT,
CUMULATIVE_LESS_THAN_PERIOD, RETAINAGE_MISMATCH, PERCENT_OUT_OF_RANGE,
PROGRESS_LAG, SHARE_SUM_NOT_100, INVALID_DATE, DATE_ORDER,
DURATION_MISMATCH, ARITHMETIC_MISMATCH.

## POST /api/export
Same request body; returns the check report as CSV
(`text/csv; charset=utf-8`, UTF-8 BOM, `lang` selects header/message language).
