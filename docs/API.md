# API

Base: `http://127.0.0.1:8918`（本機服務 / local service）

## GET /api/health
`{"status":"ok","service":"taiwan-public-works-doc-check","version":"1.1.0"}`

## GET /api/rules
回傳文件類型（章節、依據、來源 id）、法規引用庫、官方來源（含實測日期與 HTTP 狀態）、品質管理制度概念摘要 `concepts`（三級品管/PDCA/ISO 9000概念/採購法條文/不預先通知查核/改善逾期/懲罰性違約金/全民督工/檔案管理，附 source_ids）。
Returns document types (sections, basis, source ids), citation library, official sources (checked date, HTTP status) and quality-system concept summaries (`concepts`, with source_ids).

## GET /api/example?lang=zh|en&doc_type=quality|inspection-improvement
合成範例（品質計畫或查核缺失改善報告，含刻意植入缺失，無個資；其他 doc_type 回品質計畫範例）。
Synthetic example (quality plan or inspection improvement report with planted defects, no personal data; other doc_type values return the quality-plan example).

## POST /api/check
Request:
```json
{"doc_type": "quality|supervision|construction|valuation|outflow|inspection-improvement|inspection-record|citizen-supervision|archives|general",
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
DURATION_MISMATCH, ARITHMETIC_MISMATCH, PDCA_INCOMPLETE,
THREE_TIER_INCOMPLETE, GPA_ARTICLE_UNSPECIFIED,
INSPECTION_GRADE_MISMATCH, GRADE_C_ACTION_MISSING, PENALTY_OVER_CAP,
IMPROVEMENT_OVERDUE, IMPROVEMENT_COMPLETION_MISSING,
OVERDUE_REASON_MISSING, CITIZEN_RESPONSE_LATE,
CITIZEN_IMPROVEMENT_LATE, ARCHIVE_DESTRUCTION_APPROVAL_MISSING
(category `quality` for the v1.1.0 quality-system checks).

## POST /api/export
Same request body; returns the check report as CSV
(`text/csv; charset=utf-8`, UTF-8 BOM, `lang` selects header/message language).
