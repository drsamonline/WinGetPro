use crate::model::PackageRow;

pub fn looks_like_exact_id(package: &str) -> bool {
    let trimmed = package.trim();
    !trimmed.is_empty()
        && !trimmed.contains(' ')
        && trimmed.contains('.')
        && trimmed.chars().all(|c| c.is_ascii_alphanumeric() || "._+-".contains(c))
}

pub fn parse_msi_guid(raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    let bytes = trimmed.as_bytes();
    if bytes.len() != 38 || bytes[0] != b'{' || bytes[37] != b'}' {
        return None;
    }
    let inner = &trimmed[1..37];
    let groups: Vec<&str> = inner.split('-').collect();
    let expected = [8usize, 4, 4, 4, 12];
    if groups.len() != expected.len() {
        return None;
    }
    for (part, want_len) in groups.iter().zip(expected.iter()) {
        if part.len() != *want_len || !part.chars().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
    }
    Some(trimmed.to_ascii_uppercase())
}

pub fn parse_winget_table(stdout: &str) -> Vec<PackageRow> {
    let lines: Vec<&str> = stdout
        .lines()
        .map(|l| l.split('\r').next_back().unwrap_or(l).trim_end())
        .collect();
    let Some(div_idx) = find_divider_line(&lines) else {
        return Vec::new();
    };
    if div_idx == 0 {
        return Vec::new();
    }
    let header = lines[div_idx - 1];
    let offsets = column_offsets(header);
    if offsets.len() < 2 {
        return Vec::new();
    }
    lines[div_idx + 1..]
        .iter()
        .filter_map(|line| parse_row_with_offsets(line, &offsets))
        .collect()
}

fn find_divider_line(lines: &[&str]) -> Option<usize> {
    lines.iter().position(|line| {
        let trimmed = line.trim();
        trimmed.len() >= 10 && trimmed.chars().all(|c| c == '-')
    })
}

fn column_offsets(header: &str) -> Vec<(&'static str, usize)> {
    let candidates = ["Name", "Id", "Version", "Available", "Source", "Match"];
    let mut found = Vec::new();
    for col in candidates {
        if let Some(pos) = find_word_start(header, col) {
            found.push((col, pos));
        }
    }
    found.sort_by_key(|(_, pos)| *pos);
    found
}

fn find_word_start(haystack: &str, word: &str) -> Option<usize> {
    let mut offset = 0;
    for chunk in haystack.split_inclusive(' ') {
        let clean = chunk.trim_end();
        if clean == word {
            return Some(offset);
        }
        offset += chunk.len();
    }
    if haystack.trim_end() == word {
        return Some(0);
    }
    None
}

fn slice_col(line: &str, start: usize, end: Option<usize>) -> String {
    let chars: Vec<char> = line.chars().collect();
    if start >= chars.len() {
        return String::new();
    }
    let stop = end.map_or(chars.len(), |e| e.min(chars.len()));
    chars[start..stop].iter().collect::<String>().trim().to_string()
}

fn parse_row_with_offsets(line: &str, offsets: &[(&'static str, usize)]) -> Option<PackageRow> {
    let trimmed = line.trim();
    if trimmed.is_empty()
        || trimmed.ends_with("upgrades available.")
        || trimmed.ends_with("upgrade available.")
        || trimmed.starts_with('<')
    {
        return None;
    }
    let mut row = PackageRow {
        name: String::new(),
        id: String::new(),
        version: String::new(),
        available: String::new(),
        source: String::new(),
    };
    for (idx, (col_name, start)) in offsets.iter().enumerate() {
        let next_start = offsets.get(idx + 1).map(|(_, p)| *p);
        let val = slice_col(line, *start, next_start);
        match *col_name {
            "Name" => row.name = val,
            "Id" => row.id = val,
            "Version" => row.version = val,
            "Available" => row.available = val,
            "Source" => row.source = val,
            _ => {}
        }
    }
    if row.id.is_empty() || row.id.contains(' ') {
        return None;
    }
    Some(row)
}

pub fn parse_reg_msi_matches(reg_output: &str, query: &str) -> Vec<(String, String)> {
    let needle = query.trim().to_ascii_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    let mut current_guid: Option<String> = None;
    for raw_line in reg_output.lines() {
        let line = raw_line.trim();
        if line.starts_with("HKEY_") {
            let leaf = line.rsplit('\\').next().unwrap_or("");
            current_guid = parse_msi_guid(leaf);
            continue;
        }
        if let Some(guid) = current_guid.as_ref() {
            if let Some(name) = extract_display_name(line) {
                if name.to_ascii_lowercase().contains(&needle) {
                    hits.push((name, guid.clone()));
                    current_guid = None;
                }
            }
        }
    }
    hits
}

fn extract_display_name(line: &str) -> Option<String> {
    if !line.starts_with("DisplayName") {
        return None;
    }
    let parts: Vec<&str> = line.split("REG_SZ").collect();
    let val = parts.get(1)?.trim();
    if val.is_empty() { None } else { Some(val.to_string()) }
}

pub fn json_escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

pub fn package_rows_to_json(rows: &[PackageRow]) -> String {
    let items: Vec<String> = rows
        .iter()
        .map(|r| {
            format!(
                r#"{{"name":"{}","id":"{}","version":"{}","available":"{}","source":"{}"}}"#,
                json_escape(&r.name),
                json_escape(&r.id),
                json_escape(&r.version),
                json_escape(&r.available),
                json_escape(&r.source),
            )
        })
        .collect();
    format!("[{}]", items.join(","))
}
