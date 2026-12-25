# SKILL: taiwan-public-works-doc-check

台灣公共工程文件檢核（Rust axum，127.0.0.1:8918，雙語 zh-TW/English）。
Taiwan public-works document checker (Rust axum, 127.0.0.1:8918, bilingual).

## 何時使用 / When to use
- 檢核品質計畫、監造計畫、施工計畫/進度、估驗計價文件、出流管制計畫書、查核缺失改善報告、查核紀錄、全民督工處理文件、檔案清冊或一般計畫書的章節完整性、法規引用、PDCA/三級品管、常見缺失、數值一致性（v1.1.0）。
- Check chapter completeness, regulation citations, PDCA/three-tier QC, common deficiencies and numeric consistency of the above document types (v1.1.0).

## 啟動 / Run
```bash
cargo run --release   # http://127.0.0.1:8918
# systemd user socket activation: see systemd/ (idle exit 600s, IDLE_TIMEOUT_SECS=0 disables)
```

## API 快速範例 / Quick API example
```bash
curl -s http://127.0.0.1:8918/api/rules
curl -s "http://127.0.0.1:8918/api/example?lang=zh&doc_type=inspection-improvement"
curl -s -X POST http://127.0.0.1:8918/api/check -H 'Content-Type: application/json' \
  -d '{"doc_type":"quality","text":"...","lang":"zh"}'
curl -s -X POST http://127.0.0.1:8918/api/export -H 'Content-Type: application/json' \
  -d '{"doc_type":"quality","text":"...","lang":"en"}' -o report.csv
```

## 注意 / Notes
- 檢核為輔助工具，不取代機關審查或技師簽證；法規以官網最新版為準。
  Assistive only; does not replace agency review or engineer certification.
- 文件不儲存；疑似個資僅計數遮罩。請勿貼入機密文件。
  Nothing is stored; possible personal data is counted/masked. Do not paste confidential documents.
- 未內建 MCP server（見 mcp/README.md）。No built-in MCP server.
