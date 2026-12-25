// Taiwan public-works document checker
// （台灣公共工程文件檢核平台）.
//
// Assistive checker only: it does not replace agency review or a licensed
// professional engineer's certification/sign-off. Regulation text is not
// reproduced; the rule library links to official sources (PCC / MOJ Laws
// & Regulations Database / WRA), link-checked 2026-12-25, and users must
// confirm the latest version on the official site.
//
// Checks: chapter completeness per document type, expected regulation
// citations, common deficiencies (placeholders, empty sections, missing
// TOC/version/signature block, possible personal data), and numeric
// consistency (amounts, percentages, dates, duration, a x b = c lines).
// Documents are checked in memory only; nothing is stored, and possible
// personal-data values are counted/masked, never echoed back.

#[cfg(feature = "mimalloc")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

use axum::{
    extract::{DefaultBodyLimit, Query},
    http::{header, StatusCode},
    response::{Html, IntoResponse, Json},
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::HashMap;
use std::net::SocketAddr;

const INDEX: &str = include_str!("index.html");
const MAX_BODY: usize = 4 * 1024 * 1024;
const MAX_TEXT_CHARS: usize = 500_000;
const SOURCE_CHECKED: &str = "2026-12-25";

// ---------------- sources & rule library ----------------

#[derive(Serialize, Clone)]
struct Source {
    id: &'static str,
    name_zh: &'static str,
    name_en: &'static str,
    url: &'static str,
    checked: &'static str,
    http_status: u16,
    note_zh: &'static str,
    note_en: &'static str,
}

fn sources() -> Vec<Source> {
    vec![
        Source { id: "pcc", name_zh: "行政院公共工程委員會官網", name_en: "Public Construction Commission (PCC), Executive Yuan", url: "https://www.pcc.gov.tw/", checked: SOURCE_CHECKED, http_status: 200, note_zh: "品質管理作業要點、契約範本等以官網最新版為準", note_en: "Use the latest quality-management guidelines and contract templates on the PCC site" },
        Source { id: "gpa70", name_zh: "政府採購法第70條（全國法規資料庫）", name_en: "Government Procurement Act Article 70 (MOJ Laws Database)", url: "https://law.moj.gov.tw/LawClass/LawSingle.aspx?pcode=A0030057&flno=70", checked: SOURCE_CHECKED, http_status: 200, note_zh: "工程採購品質管理、查核小組之法源", note_en: "Legal basis for works quality management and inspection teams" },
        Source { id: "pcc-contract", name_zh: "工程採購契約範本（工程會，1060406核定版PDF）", name_en: "PCC works procurement contract template (2017-04-06 approved PDF)", url: "https://www.pcc.gov.tw/downloadFile?fpath=VXBsb2FkLzI5Ny9yZWxmaWxlLzAvNTE3NS9kNTAyOTc4Ny04ZTQxLTRhZDAtYWMyNS05ZjkyYzcyMDFkNGEucGRm&sname=%E5%B7%A5%E7%A8%8B%E6%8E%A1%E8%B3%BC%E5%A5%91%E7%B4%84%E7%AF%84%E6%9C%AC_1060406%E6%A0%B8%E5%AE%9A.pdf", checked: SOURCE_CHECKED, http_status: 200, note_zh: "估驗/保留款/預付款扣回/進度條款之範本依據；請至工程會官網確認最新版", note_en: "Template basis for valuation/retainage/advance-recovery/progress clauses; confirm the latest version on the PCC site" },
        Source { id: "water-act", name_zh: "水利法（全國法規資料庫，112-11-29修正）", name_en: "Water Act (MOJ Laws Database, amended 2023-11-29)", url: "https://law.moj.gov.tw/LawClass/LawAll.aspx?pcode=J0110001", checked: SOURCE_CHECKED, http_status: 200, note_zh: "第83條之7出流管制計畫書應包括事項", note_en: "Article 83-7 lists outflow-control plan contents" },
        Source { id: "outflow-regs", name_zh: "出流管制計畫書與規劃書審核監督及免辦認定辦法（114-09-03修正）", name_en: "Outflow-control plan review/supervision/exemption regulations (amended 2025-09-03)", url: "https://law.moj.gov.tw/LawClass/LawAll.aspx?pcode=J0110108", checked: SOURCE_CHECKED, http_status: 200, note_zh: "出流管制提送、審查、核定程序", note_en: "Outflow-control submission, review and approval procedure" },
        Source { id: "wra", name_zh: "經濟部水利署官網", name_en: "Water Resources Agency (WRA), MOEA", url: "https://www.wra.gov.tw/", checked: SOURCE_CHECKED, http_status: 200, note_zh: "出流管制格式與公告以水利署官網為準", note_en: "Outflow-control formats and notices per the WRA site" },
    ]
}

#[derive(Serialize, Clone)]
struct Section {
    id: &'static str,
    name_zh: &'static str,
    name_en: &'static str,
    #[serde(skip)]
    keywords: &'static [&'static str],
}

#[derive(Serialize, Clone)]
struct DocType {
    id: &'static str,
    name_zh: &'static str,
    name_en: &'static str,
    basis_zh: &'static str,
    basis_en: &'static str,
    source_ids: &'static [&'static str],
    sections: Vec<Section>,
    expected_citations: &'static [&'static str],
}

fn sec(id: &'static str, zh: &'static str, en: &'static str, kw: &'static [&'static str]) -> Section {
    Section { id, name_zh: zh, name_en: en, keywords: kw }
}

fn doc_types() -> Vec<DocType> {
    vec![
        DocType {
            id: "quality", name_zh: "品質計畫（整體）", name_en: "Quality plan (overall)",
            basis_zh: "章節依公共工程施工品質管理作業要點整體品質計畫內容整理（依工程規模縮減，以工程會官網最新版及契約為準）",
            basis_en: "Sections follow the PCC construction quality-management guidelines for overall quality plans (scale-dependent; latest PCC version and the contract prevail)",
            source_ids: &["pcc", "gpa70"],
            sections: vec![
                sec("scope", "計畫範圍", "Plan scope", &["計畫範圍", "plan scope", "scope of the plan"]),
                sec("responsibility", "管理權責及分工", "Management responsibility and division of work", &["管理權責", "管理責任", "權責分工", "management responsibility", "responsibility and division"]),
                sec("methods", "施工要領", "Construction methods", &["施工要領", "construction method"]),
                sec("qc-standards", "品質管理標準", "Quality management standards", &["品質管理標準", "quality management standard", "quality standard"]),
                sec("inspection", "材料及施工檢驗程序", "Material and construction inspection procedure", &["材料及施工檢驗", "材料與施工檢驗", "檢驗程序", "inspection procedure"]),
                sec("self-check", "自主檢查表", "Self-inspection forms", &["自主檢查表", "self-inspection", "self inspection"]),
                sec("nonconforming", "不合格品之管制", "Control of nonconforming work", &["不合格品", "nonconforming"]),
                sec("corrective", "矯正與預防措施", "Corrective and preventive action", &["矯正與預防", "矯正及預防", "corrective and preventive", "corrective action"]),
                sec("internal-audit", "內部品質稽核", "Internal quality audit", &["內部品質稽核", "品質稽核", "internal quality audit", "internal audit"]),
                sec("records", "文件紀錄管理系統", "Document and record management", &["文件紀錄管理", "文件記錄管理", "document and record", "record management"]),
            ],
            expected_citations: &["gpa", "pcc-quality"],
        },
        DocType {
            id: "supervision", name_zh: "監造計畫", name_en: "Supervision plan",
            basis_zh: "章節依監造計畫製作綱要/品質管理作業要點整理（依工程規模縮減，以工程會官網最新版及契約為準）",
            basis_en: "Sections follow the PCC supervision-plan outline / quality guidelines (scale-dependent; latest PCC version and the contract prevail)",
            source_ids: &["pcc", "gpa70"],
            sections: vec![
                sec("sup-scope", "監造範圍", "Supervision scope", &["監造範圍", "supervision scope"]),
                sec("sup-org", "監造組織", "Supervision organization", &["監造組織", "supervision organization", "supervision organisation"]),
                sec("quality-review", "品質計畫審查作業程序", "Quality-plan review procedure", &["品質計畫審查", "quality-plan review", "quality plan review"]),
                sec("construction-review", "施工計畫審查作業程序", "Construction-plan review procedure", &["施工計畫審查", "construction-plan review", "construction plan review"]),
                sec("material-sampling", "材料與設備抽驗程序及標準", "Material/equipment sampling procedure and standards", &["材料與設備抽驗", "材料設備抽驗", "抽驗程序", "sampling procedure"]),
                sec("site-check", "施工抽查程序及標準", "Construction spot-check procedure and standards", &["施工抽查", "spot-check", "spot check"]),
                sec("sup-audit", "品質稽核", "Quality audit", &["品質稽核", "quality audit"]),
                sec("sup-records", "文件紀錄管理系統", "Document and record management", &["文件紀錄管理", "文件記錄管理", "document and record", "record management"]),
            ],
            expected_citations: &["gpa", "pcc-quality"],
        },
        DocType {
            id: "construction", name_zh: "施工計畫／施工進度", name_en: "Construction plan / progress",
            basis_zh: "常見施工計畫與進度管理章節檢核清單（輔助整理，實際以契約、圖說與機關規定為準）",
            basis_en: "Common construction-plan and progress-management checklist (assistive; the contract, drawings and agency rules prevail)",
            source_ids: &["pcc", "pcc-contract", "gpa70"],
            sections: vec![
                sec("overview", "工程概要", "Project overview", &["工程概要", "工程概述", "project overview"]),
                sec("method", "施工方法／施工要領", "Construction method", &["施工方法", "施工要領", "construction method"]),
                sec("schedule", "預定進度表／施工進度", "Planned schedule / progress", &["預定進度", "施工進度", "進度表", "planned schedule", "construction schedule", "progress schedule"]),
                sec("resources", "人力機具材料計畫", "Labour, equipment and materials plan", &["人力", "機具", "材料進場", "labour", "labor", "equipment and materials"]),
                sec("safety", "職業安全衛生", "Occupational safety and health", &["安全衛生", "職業安全", "occupational safety", "safety and health"]),
                sec("environment", "環境保護", "Environmental protection", &["環境保護", "環保", "environmental protection"]),
                sec("traffic", "交通維持", "Traffic maintenance", &["交通維持", "traffic maintenance", "traffic management"]),
                sec("emergency", "緊急應變", "Emergency response", &["緊急應變", "emergency response"]),
            ],
            expected_citations: &["gpa", "osha"],
        },
        DocType {
            id: "valuation", name_zh: "估驗計價／請款文件", name_en: "Valuation / payment documents",
            basis_zh: "項目依工程採購契約範本估驗、保留款、預付款扣回、物價指數調整條款整理（以契約約定為準）",
            basis_en: "Items follow the PCC contract template valuation, retainage, advance-recovery and price-adjustment clauses (the contract prevails)",
            source_ids: &["pcc-contract", "pcc"],
            sections: vec![
                sec("valuation-detail", "估驗明細", "Valuation details", &["估驗明細", "valuation detail"]),
                sec("contract-amount", "契約金額", "Contract amount", &["契約金額", "契約價金", "contract amount"]),
                sec("period-amount", "本期估驗金額", "Period valuation amount", &["本期估驗", "period valuation"]),
                sec("cumulative", "累計估驗金額", "Cumulative valuation amount", &["累計估驗", "cumulative valuation"]),
                sec("retainage", "保留款", "Retainage", &["保留款", "retainage", "retention"]),
                sec("advance", "預付款扣回", "Advance-payment recovery", &["預付款扣回", "扣回預付款", "advance-payment recovery", "advance recovery"]),
                sec("price-adjustment", "物價指數調整", "Price-index adjustment", &["物價指數調整", "物價調整", "price-index adjustment", "price adjustment"]),
                sec("deductions", "扣款", "Deductions", &["扣款", "deduction"]),
            ],
            expected_citations: &["contract-template"],
        },
        DocType {
            id: "outflow", name_zh: "出流管制計畫書", name_en: "Outflow-control plan",
            basis_zh: "章節依水利法第83條之7出流管制計畫書應包括事項整理（格式與審查以水利署/主管機關最新規定為準）",
            basis_en: "Sections follow Water Act Article 83-7 outflow-control plan contents (latest WRA/authority format and review rules prevail)",
            source_ids: &["water-act", "outflow-regs", "wra"],
            sections: vec![
                sec("dev-overview", "土地開發利用概述", "Land development overview", &["土地開發利用概述", "開發利用概述", "land development overview", "development overview"]),
                sec("site-survey", "基地現況調查", "Site status survey", &["基地現況調查", "現況調查", "site status survey", "site survey"]),
                sec("peak-reduction", "削減洪峰流量方案", "Peak-flow reduction scheme", &["削減洪峰", "洪峰流量", "peak-flow reduction", "peak flow reduction"]),
                sec("works-plan", "工程計畫", "Works plan", &["工程計畫", "works plan", "construction plan"]),
                sec("omm", "使用、管理與維護計畫", "Use, management and maintenance plan", &["管理與維護", "維護計畫", "management and maintenance", "maintenance plan"]),
                sec("self-check-form", "自主檢核表", "Self-check form", &["自主檢核表", "self-check form", "self check form"]),
                sec("application", "申請表／案件編號", "Application form / case number", &["申請表", "案件編號", "application form", "case number"]),
                sec("engineer", "承辦技師簽證", "Licensed engineer certification", &["承辦技師", "技師簽證", "licensed engineer", "engineer certification"]),
            ],
            expected_citations: &["water-act", "outflow-regs-cite"],
        },
        DocType {
            id: "general", name_zh: "一般計畫書／文件", name_en: "General plan / document",
            basis_zh: "一般計畫書常見章節檢核清單（輔助整理，實際以機關格式規定為準）",
            basis_en: "Common general-plan checklist (assistive; the agency format rules prevail)",
            source_ids: &["pcc"],
            sections: vec![
                sec("gen-scope", "計畫範圍／目的", "Scope / purpose", &["計畫範圍", "計畫目的", "scope", "purpose"]),
                sec("gen-basis", "辦理依據", "Basis / references", &["辦理依據", "法令依據", "依據", "basis", "reference"]),
                sec("gen-method", "執行方法／內容", "Method / contents", &["執行方法", "辦理內容", "method", "contents"]),
                sec("gen-schedule", "期程／進度", "Schedule", &["期程", "進度", "schedule"]),
                sec("gen-roles", "權責分工", "Roles and responsibilities", &["權責分工", "分工", "responsibilities", "division of work"]),
                sec("gen-attachments", "附件", "Attachments", &["附件", "attachment", "appendix"]),
            ],
            expected_citations: &[],
        },
    ]
}

#[derive(Serialize, Clone)]
struct Citation {
    id: &'static str,
    name_zh: &'static str,
    name_en: &'static str,
    #[serde(skip)]
    aliases: &'static [&'static str],
    source_id: &'static str,
}

fn citations() -> Vec<Citation> {
    vec![
        Citation { id: "gpa", name_zh: "政府採購法", name_en: "Government Procurement Act", aliases: &["政府採購法", "government procurement act"], source_id: "gpa70" },
        Citation { id: "pcc-quality", name_zh: "公共工程施工品質管理作業要點", name_en: "PCC construction quality-management guidelines", aliases: &["公共工程施工品質管理作業要點", "施工品質管理作業要點", "quality-management guidelines", "quality management guidelines"], source_id: "pcc" },
        Citation { id: "contract-template", name_zh: "工程採購契約範本／契約約定", name_en: "Works procurement contract template / contract terms", aliases: &["工程採購契約範本", "契約範本", "契約約定", "contract template", "contract terms"], source_id: "pcc-contract" },
        Citation { id: "water-act", name_zh: "水利法", name_en: "Water Act", aliases: &["水利法", "water act"], source_id: "water-act" },
        Citation { id: "outflow-regs-cite", name_zh: "出流管制計畫書與規劃書審核監督及免辦認定辦法", name_en: "Outflow-control plan review/supervision/exemption regulations", aliases: &["出流管制計畫書與規劃書審核監督及免辦認定辦法", "出流管制", "outflow-control", "outflow control"], source_id: "outflow-regs" },
        Citation { id: "osha", name_zh: "職業安全衛生法", name_en: "Occupational Safety and Health Act", aliases: &["職業安全衛生法", "occupational safety and health act"], source_id: "pcc" },
        Citation { id: "construction-act", name_zh: "營造業法", name_en: "Construction Industry Act", aliases: &["營造業法", "construction industry act"], source_id: "pcc" },
        Citation { id: "engineer-act", name_zh: "技師法", name_en: "Professional Engineers Act", aliases: &["技師法", "professional engineers act"], source_id: "pcc" },
    ]
}

// ---------------- check engine ----------------

#[derive(Deserialize)]
struct CheckReq {
    doc_type: String,
    text: String,
    #[serde(default)]
    lang: Option<String>,
}

#[derive(Serialize, Clone)]
struct Finding {
    code: &'static str,
    severity: &'static str, // error | warn | info
    category: &'static str,
    message_zh: String,
    message_en: String,
    detail: String,
    line: Option<usize>,
}

#[derive(Serialize)]
struct SectionResult {
    id: &'static str,
    name_zh: &'static str,
    name_en: &'static str,
    present: bool,
}

#[derive(Serialize)]
struct CitationResult {
    id: &'static str,
    name_zh: &'static str,
    name_en: &'static str,
    present: bool,
    expected: bool,
    source_id: &'static str,
}

#[derive(Serialize)]
struct CheckResult {
    doc_type: String,
    score: i64,
    completeness_pct: f64,
    sections: Vec<SectionResult>,
    citations: Vec<CitationResult>,
    findings: Vec<Finding>,
    stats: serde_json::Value,
    disclaimer_zh: &'static str,
    disclaimer_en: &'static str,
}

fn finding(code: &'static str, sev: &'static str, cat: &'static str, zh: String, en: String, detail: String, line: Option<usize>) -> Finding {
    Finding { code, severity: sev, category: cat, message_zh: zh, message_en: en, detail, line }
}

fn contains_ci(hay_lower: &str, needle: &str) -> bool {
    hay_lower.contains(&needle.to_lowercase())
}

/// Parse the first number after `label` on a line. Handles commas,
/// full-width digits, 萬元/萬元 multiplier handled by caller via unit text.
fn parse_number_after(line: &str, label_end: usize) -> Option<f64> {
    let rest: String = line[label_end..]
        .chars()
        .map(|c| match c {
            '０'..='９' => char::from_u32(c as u32 - '０' as u32 + '0' as u32).unwrap(),
            '．' => '.',
            '，' => ',',
            other => other,
        })
        .collect();
    let bytes: Vec<char> = rest.chars().collect();
    let mut i = 0;
    while i < bytes.len() && !(bytes[i].is_ascii_digit() || (bytes[i] == '-' && i + 1 < bytes.len() && bytes[i + 1].is_ascii_digit())) {
        // stop if another label-ish colon section starts far away
        if i > 40 { return None; }
        i += 1;
    }
    if i >= bytes.len() { return None; }
    let start = i;
    if bytes[i] == '-' { i += 1; }
    let mut seen_dot = false;
    while i < bytes.len() && (bytes[i].is_ascii_digit() || bytes[i] == ',' || (bytes[i] == '.' && !seen_dot)) {
        if bytes[i] == '.' { seen_dot = true; }
        i += 1;
    }
    let num_str: String = bytes[start..i].iter().filter(|c| **c != ',').collect();
    let mut v: f64 = num_str.parse().ok()?;
    let tail: String = bytes[i..].iter().take(4).collect();
    if tail.starts_with("萬元") || tail.starts_with("萬") {
        v *= 10_000.0;
    } else if tail.starts_with("億元") || tail.starts_with('億') {
        v *= 100_000_000.0;
    }
    Some(v)
}

/// Collect labeled values: label aliases -> Vec<(value, line_no)>
fn labeled_values(lines: &[&str], aliases: &[&str]) -> Vec<(f64, usize)> {
    let mut out = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        let lower = line.to_lowercase();
        for alias in aliases {
            if let Some(pos) = lower.find(&alias.to_lowercase()) {
                // byte index in lower may differ for CJK? to_lowercase keeps
                // CJK byte length; ASCII aliases are fine. Use char count map.
                let char_pos = lower[..pos].chars().count();
                let byte_pos = line.char_indices().nth(char_pos + alias.chars().count()).map(|(b, _)| b).unwrap_or(line.len());
                if let Some(v) = parse_number_after(line, byte_pos) {
                    out.push((v, idx + 1));
                }
                break;
            }
        }
    }
    out
}

fn first_value(vals: &[(f64, usize)]) -> Option<f64> {
    vals.first().map(|v| v.0)
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Date { y: i64, m: u32, d: u32 }

fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 { 29 } else { 28 },
        _ => 0,
    }
}

fn valid_date(dt: Date) -> bool {
    dt.m >= 1 && dt.m <= 12 && dt.d >= 1 && dt.d <= days_in_month(dt.y, dt.m)
}

/// Days since civil epoch (Howard Hinnant algorithm).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y_adj = if m <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = y_adj - era * 400;
    let mp = ((m + 9) % 12) as i64;
    let doy = (153 * mp + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn diff_days(a: Date, b: Date) -> i64 {
    days_from_civil(b.y, b.m, b.d) - days_from_civil(a.y, a.m, a.d)
}

/// Extract dates: YYYY-MM-DD, YYYY/MM/DD, ROC YYY/MM/DD, 民國YYY年M月D日,
/// YYYY年M月D日. Returns (date, raw, line, valid).
fn extract_dates(lines: &[&str]) -> Vec<(Date, String, usize, bool)> {
    let mut out = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        let chars: Vec<char> = line.chars().collect();
        let mut i = 0;
        while i < chars.len() {
            if chars[i].is_ascii_digit() {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_digit() { i += 1; }
                let ylen = i - start;
                if (ylen == 4 || ylen == 3) && i < chars.len() && (chars[i] == '-' || chars[i] == '/' || chars[i] == '年') {
                    let sep = chars[i];
                    let y_str: String = chars[start..i].iter().collect();
                    let mut j = i + 1;
                    let m_start = j;
                    while j < chars.len() && chars[j].is_ascii_digit() && j - m_start < 2 { j += 1; }
                    if j > m_start && j < chars.len() && ((sep != '年' && chars[j] == sep) || (sep == '年' && chars[j] == '月')) {
                        let m_str: String = chars[m_start..j].iter().collect();
                        let mut k = j + 1;
                        let d_start = k;
                        while k < chars.len() && chars[k].is_ascii_digit() && k - d_start < 2 { k += 1; }
                        if k > d_start {
                            let d_str: String = chars[d_start..k].iter().collect();
                            let mut y: i64 = y_str.parse().unwrap_or(0);
                            if ylen == 3 && y < 300 { y += 1911; } // ROC year
                            let dt = Date { y, m: m_str.parse().unwrap_or(0), d: d_str.parse().unwrap_or(0) };
                            let raw: String = chars[start..k].iter().collect();
                            out.push((dt, raw, idx + 1, valid_date(dt)));
                            i = k;
                            continue;
                        }
                    }
                }
            } else {
                i += 1;
            }
        }
    }
    out
}

fn labeled_date(lines: &[&str], aliases: &[&str], dates: &[(Date, String, usize, bool)]) -> Option<Date> {
    for (idx, line) in lines.iter().enumerate() {
        let lower = line.to_lowercase();
        if aliases.iter().any(|a| lower.contains(&a.to_lowercase())) {
            if let Some((dt, _, _, valid)) = dates.iter().find(|(_, _, ln, _)| *ln == idx + 1) {
                if *valid { return Some(*dt); }
            }
        }
    }
    None
}

fn extract_percents(lines: &[&str]) -> Vec<(f64, usize, String)> {
    let mut out = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        let norm: String = line.chars().map(|c| if c == '％' { '%' } else { c }).collect();
        let chars: Vec<char> = norm.chars().collect();
        for i in 0..chars.len() {
            if chars[i] == '%' && i > 0 {
                let mut j = i;
                while j > 0 && (chars[j - 1].is_ascii_digit() || chars[j - 1] == '.') { j -= 1; }
                if j < i {
                    let s: String = chars[j..i].iter().collect();
                    if let Ok(v) = s.parse::<f64>() {
                        out.push((v, idx + 1, line.to_string()));
                    }
                }
            }
        }
    }
    out
}

fn is_heading(line: &str) -> bool {
    let t = line.trim();
    if t.is_empty() || t.chars().count() > 60 { return false; }
    if t.starts_with('#') { return true; }
    if t.starts_with('第') && (t.contains('章') || t.contains('節')) { return true; }
    // numbered heading like "1. xxx" / "一、xxx" short line without sentence end
    let first = t.chars().next().unwrap();
    if (first.is_ascii_digit() || "一二三四五六七八九十".contains(first))
        && (t.contains('、') || t.contains(". ") || t.contains("．"))
        && !t.ends_with('。') && !t.ends_with('.')
    {
        return true;
    }
    false
}

fn count_pii(text: &str) -> (usize, usize, usize) {
    // TW national ID: letter + [12] + 8 digits; mobile 09 + 8 digits
    // (allow dashes); email rough pattern. Values are never returned.
    let chars: Vec<char> = text.chars().collect();
    let mut id = 0;
    let mut phone = 0;
    for i in 0..chars.len() {
        if chars[i].is_ascii_alphabetic() && i + 9 < chars.len()
            && (chars[i + 1] == '1' || chars[i + 1] == '2')
            && chars[i + 2..i + 10].iter().all(|c| c.is_ascii_digit())
            && (i == 0 || !chars[i - 1].is_ascii_alphanumeric())
        { id += 1; }
        if chars[i] == '0' && i + 1 < chars.len() && chars[i + 1] == '9' {
            let mut digits = 0;
            let mut j = i;
            while j < chars.len() && digits < 10 && (chars[j].is_ascii_digit() || chars[j] == '-') {
                if chars[j].is_ascii_digit() { digits += 1; }
                j += 1;
            }
            if digits == 10 && (i == 0 || !chars[i - 1].is_ascii_digit()) { phone += 1; }
        }
    }
    let email = text.split_whitespace().filter(|w| {
        let w = w.trim_matches(|c: char| ",;:()[]<>\"'".contains(c));
        w.contains('@') && w.rsplit('@').next().map(|d| d.contains('.')).unwrap_or(false)
    }).count();
    (id, phone, email)
}

fn check_document(doc_type_id: &str, text: &str) -> Result<CheckResult, String> {
    let types = doc_types();
    let dt = types.iter().find(|t| t.id == doc_type_id)
        .ok_or_else(|| format!("unknown doc_type: {doc_type_id}"))?;
    if text.chars().count() > MAX_TEXT_CHARS {
        return Err(format!("document too large (max {MAX_TEXT_CHARS} chars)"));
    }
    let lower = text.to_lowercase();
    let lines: Vec<&str> = text.lines().collect();
    let mut findings: Vec<Finding> = Vec::new();

    if text.trim().is_empty() {
        findings.push(finding("EMPTY_DOCUMENT", "error", "format",
            "文件內容為空".into(), "Document is empty".into(), String::new(), None));
    }

    // 1) chapter completeness
    let mut sections = Vec::new();
    let mut present_count = 0;
    for s in &dt.sections {
        let present = s.keywords.iter().any(|k| contains_ci(&lower, k));
        if present { present_count += 1; } else {
            findings.push(finding("MISSING_SECTION", "error", "completeness",
                format!("缺少章節：{}", s.name_zh),
                format!("Missing section: {}", s.name_en),
                s.id.to_string(), None));
        }
        sections.push(SectionResult { id: s.id, name_zh: s.name_zh, name_en: s.name_en, present });
    }
    let completeness = if dt.sections.is_empty() { 100.0 } else { present_count as f64 * 100.0 / dt.sections.len() as f64 };

    // 2) regulation citations
    let mut citation_results = Vec::new();
    let mut citations_found = 0;
    for c in citations() {
        let present = c.aliases.iter().any(|a| contains_ci(&lower, a));
        let expected = dt.expected_citations.contains(&c.id);
        if present { citations_found += 1; }
        if expected && !present {
            findings.push(finding("MISSING_CITATION", "warn", "citation",
                format!("未引用預期法規依據：{}（請核對是否適用，並以官網最新版為準）", c.name_zh),
                format!("Expected regulation not cited: {} (confirm applicability; latest official version prevails)", c.name_en),
                c.id.to_string(), None));
        }
        citation_results.push(CitationResult { id: c.id, name_zh: c.name_zh, name_en: c.name_en, present, expected, source_id: c.source_id });
    }
    if citations_found == 0 && !text.trim().is_empty() {
        findings.push(finding("NO_CITATIONS", "warn", "citation",
            "文件未引用任何法規依據".into(), "Document cites no regulation".into(), String::new(), None));
    }

    // 3) common deficiencies
    let placeholders = ["___", "＿＿", "TBD", "待補", "待填", "待確認", "XXX", "○○", "（請填", "(請填", "Lorem"];
    let mut ph_lines: Vec<usize> = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        if placeholders.iter().any(|p| line.contains(p)) { ph_lines.push(idx + 1); }
    }
    if !ph_lines.is_empty() {
        findings.push(finding("PLACEHOLDER", "error", "deficiency",
            format!("發現 {} 處未填佔位符（待補/TBD/___等）", ph_lines.len()),
            format!("{} unfilled placeholder(s) found (TBD / ___ etc.)", ph_lines.len()),
            format!("lines: {}", ph_lines.iter().take(20).map(|n| n.to_string()).collect::<Vec<_>>().join(",")),
            ph_lines.first().copied()));
    }
    if !contains_ci(&lower, "目錄") && !contains_ci(&lower, "table of contents") && !contains_ci(&lower, "contents") {
        findings.push(finding("MISSING_TOC", "warn", "deficiency",
            "未發現目錄".into(), "No table of contents found".into(), String::new(), None));
    }
    let has_version = ["版次", "版本", "修訂", "製作日期", "version", "revision", "date:"].iter().any(|k| contains_ci(&lower, k));
    if !has_version {
        findings.push(finding("MISSING_VERSION_DATE", "warn", "deficiency",
            "未發現版次／修訂或製作日期標示".into(), "No version/revision or preparation date found".into(), String::new(), None));
    }
    let has_signature = ["簽名", "核章", "簽證", "負責人", "signature", "signed", "certification"].iter().any(|k| contains_ci(&lower, k));
    if !has_signature {
        findings.push(finding("MISSING_SIGNATURE", "warn", "deficiency",
            "未發現簽名／核章／簽證欄位（送審文件通常需要）".into(),
            "No signature / seal / certification block found (usually required for submission)".into(), String::new(), None));
    }
    // headings: duplicates + empty sections
    let mut heading_map: HashMap<String, usize> = HashMap::new();
    let mut heading_lines: Vec<usize> = Vec::new();
    for (idx, line) in lines.iter().enumerate() {
        if is_heading(line) {
            heading_lines.push(idx);
            let key = line.trim().trim_start_matches('#').trim().to_string();
            *heading_map.entry(key).or_insert(0) += 1;
        }
    }
    for (h, n) in &heading_map {
        if *n > 1 {
            findings.push(finding("DUPLICATE_HEADING", "warn", "deficiency",
                format!("章節標題重複出現 {n} 次：{h}"),
                format!("Heading repeated {n} times: {h}"), String::new(), None));
        }
    }
    for &hi in &heading_lines {
        let mut body_chars = 0usize;
        for line in lines.iter().skip(hi + 1) {
            if is_heading(line) { break; }
            body_chars += line.trim().chars().count();
        }
        if body_chars < 10 {
            findings.push(finding("EMPTY_SECTION", "warn", "deficiency",
                format!("章節內容過少或為空：{}", lines[hi].trim()),
                format!("Section body is empty or too short: {}", lines[hi].trim()),
                String::new(), Some(hi + 1)));
        }
    }
    let (id_n, phone_n, email_n) = count_pii(text);
    if id_n + phone_n + email_n > 0 {
        findings.push(finding("POSSIBLE_PII", "warn", "deficiency",
            format!("偵測到疑似個資（身分證字號 {id_n}、手機 {phone_n}、Email {email_n}）；公開或送出前請捨棄/遮罩，本工具不儲存文件"),
            format!("Possible personal data detected (national ID {id_n}, mobile {phone_n}, email {email_n}); remove/mask before sharing. This tool stores nothing"),
            "values masked".into(), None));
    }

    // 4) numeric consistency
    let contract = labeled_values(&lines, &["契約金額", "契約價金", "contract amount"]);
    let cumulative = labeled_values(&lines, &["累計估驗金額", "累計估驗", "cumulative valuation amount", "cumulative valuation"]);
    let period = labeled_values(&lines, &["本期估驗金額", "本期估驗", "period valuation amount", "period valuation"]);
    let retainage = labeled_values(&lines, &["保留款", "retainage"]);
    let total_amt = labeled_values(&lines, &["總金額", "合計金額", "total amount"]);

    for (name_zh, name_en, vals) in [
        ("契約金額", "contract amount", &contract),
        ("累計估驗金額", "cumulative valuation amount", &cumulative),
        ("本期估驗金額", "period valuation amount", &period),
        ("總金額", "total amount", &total_amt),
    ] {
        let mut uniq: Vec<f64> = Vec::new();
        for (v, _) in vals { if !uniq.iter().any(|u| (u - v).abs() < 0.5) { uniq.push(*v); } }
        if uniq.len() > 1 {
            findings.push(finding("AMOUNT_INCONSISTENT", "error", "numeric",
                format!("「{name_zh}」出現不一致數值：{}", uniq.iter().map(|v| format!("{v:.0}")).collect::<Vec<_>>().join(" / ")),
                format!("Inconsistent values for {name_en}: {}", uniq.iter().map(|v| format!("{v:.0}")).collect::<Vec<_>>().join(" / ")),
                String::new(), vals.first().map(|v| v.1)));
        }
    }
    if let (Some(c), Some(cum)) = (first_value(&contract), first_value(&cumulative)) {
        if cum > c + 0.5 {
            findings.push(finding("CUMULATIVE_OVER_CONTRACT", "error", "numeric",
                format!("累計估驗金額 {cum:.0} 超過契約金額 {c:.0}"),
                format!("Cumulative valuation {cum:.0} exceeds contract amount {c:.0}"),
                String::new(), cumulative.first().map(|v| v.1)));
        }
    }
    if let (Some(c), Some(p)) = (first_value(&contract), first_value(&period)) {
        if p > c + 0.5 {
            findings.push(finding("PERIOD_OVER_CONTRACT", "error", "numeric",
                format!("本期估驗金額 {p:.0} 超過契約金額 {c:.0}"),
                format!("Period valuation {p:.0} exceeds contract amount {c:.0}"),
                String::new(), period.first().map(|v| v.1)));
        }
    }
    if let (Some(cum), Some(p)) = (first_value(&cumulative), first_value(&period)) {
        if cum + 0.5 < p {
            findings.push(finding("CUMULATIVE_LESS_THAN_PERIOD", "warn", "numeric",
                format!("累計估驗金額 {cum:.0} 小於本期估驗金額 {p:.0}，請核對"),
                format!("Cumulative valuation {cum:.0} is less than period valuation {p:.0}; please verify"),
                String::new(), cumulative.first().map(|v| v.1)));
        }
    }
    if let (Some(r), Some(p)) = (first_value(&retainage), first_value(&period)) {
        let expected = (p * 0.05).round();
        if (r - expected).abs() > 1.0 && (r - expected).abs() > p * 0.005 {
            findings.push(finding("RETAINAGE_MISMATCH", "warn", "numeric",
                format!("保留款 {r:.0} 與本期估驗 5%（{expected:.0}）不一致；若契約比例不同請註明"),
                format!("Retainage {r:.0} differs from 5% of period valuation ({expected:.0}); note if the contract rate differs"),
                String::new(), retainage.first().map(|v| v.1)));
        }
    }

    let percents = extract_percents(&lines);
    for (v, ln, _) in &percents {
        if *v > 100.0 || *v < 0.0 {
            findings.push(finding("PERCENT_OUT_OF_RANGE", "warn", "numeric",
                format!("百分比 {v}% 超出 0–100 範圍（若為漲幅等請確認脈絡）"),
                format!("Percentage {v}% is outside 0-100 (confirm context, e.g. growth rate)"),
                String::new(), Some(*ln)));
        }
    }
    let planned = labeled_values(&lines, &["預定進度", "planned progress"]);
    let actual = labeled_values(&lines, &["實際進度", "actual progress"]);
    if let (Some(pl), Some(ac)) = (first_value(&planned), first_value(&actual)) {
        if ac < pl - 0.01 {
            findings.push(finding("PROGRESS_LAG", "warn", "numeric",
                format!("實際進度 {ac}% 落後預定進度 {pl}%（落後 {:.2} 個百分點）", pl - ac),
                format!("Actual progress {ac}% lags planned progress {pl}% (by {:.2} points)", pl - ac),
                String::new(), actual.first().map(|v| v.1)));
        }
    }
    // component shares should sum to 100
    let shares: Vec<f64> = percents.iter()
        .filter(|(_, _, line)| line.contains("占比") || line.contains("比例") || line.to_lowercase().contains("share"))
        .map(|(v, _, _)| *v).collect();
    if shares.len() >= 3 {
        let sum: f64 = shares.iter().sum();
        if (sum - 100.0).abs() > 0.5 {
            findings.push(finding("SHARE_SUM_NOT_100", "warn", "numeric",
                format!("占比/比例百分比合計 {sum:.2}%，不等於 100%"),
                format!("Share percentages sum to {sum:.2}%, not 100%"),
                String::new(), None));
        }
    }

    // dates
    let dates = extract_dates(&lines);
    for (_, raw, ln, valid) in &dates {
        if !valid {
            findings.push(finding("INVALID_DATE", "error", "numeric",
                format!("日期不存在或格式錯誤：{raw}"),
                format!("Invalid date: {raw}"), String::new(), Some(*ln)));
        }
    }
    let start = labeled_date(&lines, &["開工日期", "開工日", "start date"], &dates);
    let finish = labeled_date(&lines, &["竣工日期", "完工日期", "竣工日", "completion date", "finish date"], &dates);
    if let (Some(s), Some(f)) = (start, finish) {
        let span = diff_days(s, f);
        if span < 0 {
            findings.push(finding("DATE_ORDER", "error", "numeric",
                "竣工/完工日期早於開工日期".into(),
                "Completion date is before the start date".into(), String::new(), None));
        } else {
            let duration = labeled_values(&lines, &["工期", "duration"]);
            if let Some(d) = first_value(&duration) {
                if (d - span as f64).abs() > 1.0 {
                    findings.push(finding("DURATION_MISMATCH", "warn", "numeric",
                        format!("工期標示 {d:.0} 天，與開工至竣工相差 {span} 天不一致（請確認含/不含首尾日）"),
                        format!("Stated duration {d:.0} days differs from start-to-completion span {span} days (check inclusive counting)"),
                        String::new(), duration.first().map(|v| v.1)));
                }
            }
        }
    }

    // a x b = c arithmetic lines
    for (idx, line) in lines.iter().enumerate() {
        let norm = line.replace('×', "x").replace('*', "x").replace('＝', "=");
        if let Some((lhs, rhs)) = norm.split_once('=') {
            if let Some((a_s, b_s)) = lhs.rsplit_once('x') {
                let parse_tail = |s: &str| -> Option<f64> {
                    let t: String = s.trim_end().chars().rev().take_while(|c| c.is_ascii_digit() || *c == ',' || *c == '.').collect::<String>().chars().rev().collect();
                    t.replace(',', "").parse().ok()
                };
                let parse_head = |s: &str| -> Option<f64> {
                    let t: String = s.trim_start().chars().take_while(|c| c.is_ascii_digit() || *c == ',' || *c == '.').collect();
                    t.replace(',', "").parse().ok()
                };
                if let (Some(a), Some(b), Some(c)) = (parse_tail(a_s), parse_head(b_s), parse_head(rhs)) {
                    let expected = a * b;
                    if (expected - c).abs() > 1.0 && (expected - c).abs() > expected.abs() * 0.01 {
                        findings.push(finding("ARITHMETIC_MISMATCH", "warn", "numeric",
                            format!("乘法驗算不一致：{a} x {b} = {expected:.2}，文件標示 {c}"),
                            format!("Multiplication mismatch: {a} x {b} = {expected:.2}, document states {c}"),
                            String::new(), Some(idx + 1)));
                    }
                }
            }
        }
    }

    let errors = findings.iter().filter(|f| f.severity == "error").count() as i64;
    let warns = findings.iter().filter(|f| f.severity == "warn").count() as i64;
    let score = (100 - errors * 8 - warns * 3).max(0);

    Ok(CheckResult {
        doc_type: doc_type_id.to_string(),
        score,
        completeness_pct: (completeness * 10.0).round() / 10.0,
        sections,
        citations: citation_results,
        findings,
        stats: json!({
            "chars": text.chars().count(),
            "lines": lines.len(),
            "headings": heading_lines.len(),
            "dates_found": dates.len(),
            "percents_found": percents.len(),
            "citations_found": citations_found,
            "errors": errors,
            "warnings": warns,
        }),
        disclaimer_zh: "檢核為輔助工具，不取代機關審查或技師簽證；法規以官網最新版為準。",
        disclaimer_en: "Assistive checker only; it does not replace agency review or licensed-engineer certification. Latest official regulations prevail.",
    })
}

fn export_csv(result: &CheckResult, lang: &str) -> String {
    let en = lang == "en";
    let mut out = String::from("\u{feff}");
    if en {
        out.push_str("code,severity,category,message,detail,line\n");
    } else {
        out.push_str("代碼,嚴重度,類別,訊息,明細,行號\n");
    }
    let esc = |s: &str| format!("\"{}\"", s.replace('"', "\"\""));
    for f in &result.findings {
        out.push_str(&format!("{},{},{},{},{},{}\n",
            esc(f.code), esc(f.severity), esc(f.category),
            esc(if en { &f.message_en } else { &f.message_zh }),
            esc(&f.detail),
            f.line.map(|n| n.to_string()).unwrap_or_default()));
    }
    out.push_str(&format!("{},{},{},{},{},{}\n",
        esc("SUMMARY"), esc("info"), esc("summary"),
        esc(&if en {
            format!("score {} / completeness {}%", result.score, result.completeness_pct)
        } else {
            format!("分數 {} / 章節完整度 {}%", result.score, result.completeness_pct)
        }),
        esc(""), ""));
    out
}

// ---------------- synthetic examples (no personal data) ----------------

fn example_text(lang: &str) -> &'static str {
    if lang == "en" {
        EXAMPLE_EN
    } else {
        EXAMPLE_ZH
    }
}

const EXAMPLE_ZH: &str = "\
# 示範排水改善工程品質計畫（合成範例，非機關文件）
版次：第1版，製作日期：2026-02-30
目錄
第一章 計畫範圍
本計畫範圍為示範排水改善工程，依據政府採購法辦理。
第二章 管理權責及分工
品管組織與權責分工如下，負責人簽名：___
第三章 施工要領
施工要領依圖說辦理，數量驗算：3 x 333.5 = 900
第四章 品質管理標準
品質管理標準依契約規範。
第五章 材料及施工檢驗程序
材料及施工檢驗程序如下。
第六章 自主檢查表
自主檢查表格式如附件。
第七章 矯正與預防措施
矯正與預防措施如下。
第八章 文件紀錄管理系統
文件紀錄管理系統如下。
契約金額：10,000,000 元
本期估驗金額：2,000,000 元
累計估驗金額：12,000,000 元
保留款：50,000 元
預定進度：60%
實際進度：45%
開工日期：2026-01-01
竣工日期：2026-06-30
工期：120 天
";

const EXAMPLE_EN: &str = "\
# Demo Drainage Improvement Quality Plan (synthetic example, not an agency document)
Version: 1, Date: 2026-02-30
Table of contents
Chapter 1 Plan scope
The plan scope covers the demo drainage works under the Government Procurement Act.
Chapter 2 Management responsibility and division of work
Quality organization and responsibilities are listed below. Signature: ___
Chapter 3 Construction methods
Construction methods follow the drawings. Quantity check: 3 x 333.5 = 900
Chapter 4 Quality management standards
Quality management standards follow the contract.
Chapter 5 Material and construction inspection procedure
The inspection procedure is described below.
Chapter 6 Self-inspection forms
Self-inspection form format is attached.
Chapter 7 Corrective and preventive action
Corrective and preventive action is described below.
Chapter 8 Document and record management
The document and record management system is described below.
Contract amount: 10,000,000
Period valuation amount: 2,000,000
Cumulative valuation amount: 12,000,000
Retainage: 50,000
Planned progress: 60%
Actual progress: 45%
Start date: 2026-01-01
Completion date: 2026-06-30
Duration: 120 days
";

// ---------------- HTTP handlers ----------------

async fn health() -> Json<serde_json::Value> {
    Json(json!({"status": "ok", "service": "taiwan-public-works-doc-check", "version": env!("CARGO_PKG_VERSION")}))
}

async fn api_rules() -> Json<serde_json::Value> {
    Json(json!({
        "doc_types": doc_types(),
        "citations": citations(),
        "sources": sources(),
        "source_checked": SOURCE_CHECKED,
        "disclaimer_zh": "檢核為輔助工具，不取代機關審查或技師簽證；法規以官網最新版為準。",
        "disclaimer_en": "Assistive checker only; it does not replace agency review or licensed-engineer certification. Latest official regulations prevail.",
    }))
}

async fn api_example(Query(q): Query<HashMap<String, String>>) -> Json<serde_json::Value> {
    let lang = q.get("lang").map(|s| s.as_str()).unwrap_or("zh");
    Json(json!({"doc_type": "quality", "lang": lang, "text": example_text(lang),
        "note_zh": "合成範例，含刻意植入缺失（缺章節/佔位符/金額超契約/進度落後/日期錯誤等），無個資",
        "note_en": "Synthetic example with planted defects (missing sections, placeholder, over-contract amount, progress lag, invalid date); no personal data"}))
}

async fn api_check(Json(req): Json<CheckReq>) -> impl IntoResponse {
    match check_document(&req.doc_type, &req.text) {
        Ok(r) => (StatusCode::OK, Json(serde_json::to_value(r).unwrap())).into_response(),
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"error": e}))).into_response(),
    }
}

async fn api_export(Json(req): Json<CheckReq>) -> impl IntoResponse {
    match check_document(&req.doc_type, &req.text) {
        Ok(r) => {
            let lang = req.lang.as_deref().unwrap_or("zh");
            (
                StatusCode::OK,
                [(header::CONTENT_TYPE, "text/csv; charset=utf-8"),
                 (header::CONTENT_DISPOSITION, "attachment; filename=\"doc-check-report.csv\"")],
                export_csv(&r, lang),
            ).into_response()
        }
        Err(e) => (StatusCode::BAD_REQUEST, Json(json!({"error": e}))).into_response(),
    }
}

// systemd socket activation + idle auto-exit (no extra dependencies).
static LAST_ACTIVITY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
fn idle_now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
async fn track_activity(
    req: axum::extract::Request,
    next: axum::middleware::Next,
) -> axum::response::Response {
    LAST_ACTIVITY.store(idle_now_secs(), std::sync::atomic::Ordering::Relaxed);
    next.run(req).await
}
fn spawn_idle_exit() {
    LAST_ACTIVITY.store(idle_now_secs(), std::sync::atomic::Ordering::Relaxed);
    let timeout: u64 = std::env::var("IDLE_TIMEOUT_SECS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(600);
    if timeout == 0 {
        return;
    }
    std::thread::spawn(move || loop {
        std::thread::sleep(std::time::Duration::from_secs(timeout.min(5).max(1)));
        let last = LAST_ACTIVITY.load(std::sync::atomic::Ordering::Relaxed);
        if idle_now_secs().saturating_sub(last) >= timeout {
            println!("idle timeout ({timeout}s) reached, exiting");
            std::process::exit(0);
        }
    });
}
async fn make_listener(addr: &str) -> std::io::Result<tokio::net::TcpListener> {
    let listen_fds: i32 = std::env::var("LISTEN_FDS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(0);
    if listen_fds >= 1 {
        use std::os::unix::io::FromRawFd;
        let std_listener = unsafe { std::net::TcpListener::from_raw_fd(3) };
        std_listener.set_nonblocking(true)?;
        tokio::net::TcpListener::from_std(std_listener)
    } else {
        tokio::net::TcpListener::bind(addr).await
    }
}

#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(|| async { Html(INDEX) }))
        .route("/api/health", get(health))
        .route("/api/rules", get(api_rules))
        .route("/api/example", get(api_example))
        .route("/api/check", post(api_check))
        .route("/api/export", post(api_export))
        .layer(DefaultBodyLimit::max(MAX_BODY))
        .layer(axum::middleware::from_fn(track_activity));
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8918);
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    println!("taiwan-public-works-doc-check listening on http://{addr}");
    let listener = make_listener(&addr.to_string()).await.expect("bind");
    spawn_idle_exit();
    axum::serve(listener, app).await.expect("serve");
}

// ---------------- tests ----------------

#[cfg(test)]
mod tests {
    use super::*;

    fn codes(r: &CheckResult) -> Vec<&'static str> {
        r.findings.iter().map(|f| f.code).collect()
    }

    #[test]
    fn example_has_planted_defects() {
        for lang in ["zh", "en"] {
            let r = check_document("quality", example_text(lang)).unwrap();
            let c = codes(&r);
            for expected in ["MISSING_SECTION", "MISSING_CITATION", "PLACEHOLDER",
                             "CUMULATIVE_OVER_CONTRACT", "RETAINAGE_MISMATCH",
                             "PROGRESS_LAG", "INVALID_DATE", "DURATION_MISMATCH",
                             "ARITHMETIC_MISMATCH"] {
                assert!(c.contains(&expected), "{lang} missing {expected}: {c:?}");
            }
            // missing sections: nonconforming + internal audit
            assert_eq!(r.sections.iter().filter(|s| !s.present).count(), 2, "{lang}");
            assert!(r.score < 70, "{lang} score {}", r.score);
        }
    }

    #[test]
    fn clean_quality_plan_scores_high() {
        let text = "\
# 品質計畫\n版次：第2版，製作日期：2026-01-05\n目錄\n\
第一章 計畫範圍\n本計畫範圍說明如下，內容完整敘述。\n\
第二章 管理權責及分工\n品管組織權責分工說明如下。\n\
第三章 施工要領\n各分項施工要領說明如下。\n\
第四章 品質管理標準\n品質管理標準表說明如下。\n\
第五章 材料及施工檢驗程序\n檢驗程序與頻率說明如下。\n\
第六章 自主檢查表\n自主檢查表格式說明如下。\n\
第七章 不合格品之管制\n不合格品管制程序說明如下。\n\
第八章 矯正與預防措施\n矯正與預防措施說明如下。\n\
第九章 內部品質稽核\n內部品質稽核計畫說明如下。\n\
第十章 文件紀錄管理系統\n文件紀錄管理系統說明如下。\n\
依據政府採購法第70條及公共工程施工品質管理作業要點辦理。\n\
負責人簽名：王小明（合成範例）\n\
契約金額：10,000,000 元\n本期估驗金額：2,000,000 元\n累計估驗金額：5,000,000 元\n保留款：100,000 元\n\
預定進度：50%\n實際進度：52%\n開工日期：2026-01-01\n竣工日期：2026-06-30\n工期：180 天\n";
        let r = check_document("quality", text).unwrap();
        assert_eq!(r.completeness_pct, 100.0);
        assert!(r.findings.iter().all(|f| f.severity != "error"), "{:?}", codes(&r));
        assert!(r.score >= 90, "score {} {:?}", r.score, codes(&r));
    }

    #[test]
    fn numeric_and_date_checks() {
        let text = "契約金額：100萬元\n契約金額：200萬元\n占比：40%\n占比：30%\n占比：20%\n進度：120%\n開工日期：115/02/30\n竣工日期：2025-01-01\n";
        let r = check_document("general", text).unwrap();
        let c = codes(&r);
        assert!(c.contains(&"AMOUNT_INCONSISTENT"), "{c:?}");
        assert!(c.contains(&"SHARE_SUM_NOT_100"), "{c:?}");
        assert!(c.contains(&"PERCENT_OUT_OF_RANGE"), "{c:?}");
        assert!(c.contains(&"INVALID_DATE"), "{c:?}"); // ROC 115/02/30 invalid
    }

    #[test]
    fn pii_counted_not_echoed() {
        // synthetic PII assembled at runtime so no literal PII sits in the repo
        let phone = format!("09{}-{}-{}", 12, 345, 678);
        let nid = format!("A{}23456789", 1);
        let text = format!("聯絡人手機 {phone}，身分證 {nid}，信箱 test@example.com\n目錄\n版次 1\n簽名\n");
        let r = check_document("general", &text).unwrap();
        let f = r.findings.iter().find(|f| f.code == "POSSIBLE_PII").expect("pii finding");
        assert!(!f.message_zh.contains(&phone[..4]));
        assert!(!f.message_zh.contains(&nid));
        assert!(!f.detail.contains("test@example.com"));
    }

    #[test]
    fn outflow_sections_and_citations() {
        let text = "出流管制計畫書\n目錄\n版次 1\n土地開發利用概述\n基地現況調查\n削減洪峰流量方案\n工程計畫\n使用、管理與維護計畫\n自主檢核表\n申請表 案件編號 001\n承辦技師簽證\n依據水利法第83條之7及出流管制計畫書與規劃書審核監督及免辦認定辦法\n簽名\n";
        let r = check_document("outflow", text).unwrap();
        assert_eq!(r.completeness_pct, 100.0, "{:?}", codes(&r));
        assert!(!codes(&r).contains(&"MISSING_CITATION"));
    }

    #[test]
    fn csv_export_and_rules_sources() {
        let r = check_document("quality", EXAMPLE_ZH).unwrap();
        let csv = export_csv(&r, "zh");
        assert!(csv.contains("MISSING_SECTION"));
        assert!(csv.contains("SUMMARY"));
        let csv_en = export_csv(&r, "en");
        assert!(csv_en.starts_with("\u{feff}code,severity"));
        for s in sources() {
            assert!(s.url.starts_with("https://"), "{}", s.url);
            assert_eq!(s.http_status, 200);
            assert_eq!(s.checked, "2026-12-25");
        }
        assert_eq!(doc_types().len(), 6);
    }

    #[test]
    fn unknown_type_and_empty() {
        assert!(check_document("nope", "x").is_err());
        let r = check_document("general", "").unwrap();
        assert!(codes(&r).contains(&"EMPTY_DOCUMENT"));
    }
}
