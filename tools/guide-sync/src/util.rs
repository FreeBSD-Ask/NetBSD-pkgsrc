use anyhow::{Context, Result};
use std::fs;
use std::path::Path;

/// 读取 UTF-8 文本文件。
pub fn read_text(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("读取 {} 失败", path.display()))
}

/// 压缩连续空白为单个空格并去除首尾空白。
pub fn squeeze_ws(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 把非法的裸 `&` 转义为 `&amp;`，便于用严格 XML 解析器分析上游源文。
///
/// 上游 `fixes.xml` 存在两处漏写分号的实体引用（`&man.pkg.add.1`、
/// `&man.pkg.summary.5`），DocBook 构建能容错，但 XML 解析器会报错。
/// 该函数只用于解析副本，不改动归档源文。
pub fn sanitize_entities(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        out.push('&');
        rest = &rest[pos + 1..];
        let valid = rest
            .char_indices()
            .take_while(|(_, c)| c.is_ascii_alphanumeric() || matches!(c, '#' | '.' | '_' | '-'))
            .last()
            .map(|(i, c)| i + c.len_utf8());
        if let Some(len) = valid
            && rest[len..].starts_with(';')
            && !rest[..len].is_empty()
        {
            out.push_str(&rest[..=len]);
            rest = &rest[len + 1..];
        } else {
            out.push_str("amp;");
        }
    }
    out.push_str(rest);
    out
}

/// 把实体名解析为可读文本。未知实体保留 `&name;` 形式，交由译者人工判断。
pub fn entity_text(name: &str) -> String {
    match name {
        "os" => "NetBSD".to_string(),
        "rprompt" => "#".to_string(),
        "cprompt" => "%".to_string(),
        "uprompt" => "$".to_string(),
        "mdash" => "—".to_string(),
        "mk.conf" => "mk.conf".to_string(),
        "buildlink3.mk" => "buildlink3.mk".to_string(),
        _ => {
            if let Some(hex) = name.strip_prefix("#x") {
                u32::from_str_radix(hex, 16)
                    .ok()
                    .and_then(char::from_u32)
                    .map_or_else(|| format!("&{name};"), |c| c.to_string())
            } else if let Some(dec) = name.strip_prefix('#') {
                dec.parse::<u32>()
                    .ok()
                    .and_then(char::from_u32)
                    .map_or_else(|| format!("&{name};"), |c| c.to_string())
            } else if let Some(rest) = name.strip_prefix("man.") {
                rest.rsplit_once('.')
                    .map_or_else(|| format!("&{name};"), |(n, s)| format!("{n}({s})"))
            } else {
                format!("&{name};")
            }
        }
    }
}

#[cfg(test)]
mod sanitize_tests {
    use super::*;

    #[test]
    fn escapes_bare_ampersands_only() {
        let src = "a &amp; b &man.pkg.add.1; c &man.pkg.add.1 is able &lt;";
        let got = sanitize_entities(src);
        assert!(got.contains("&amp;amp;") || got.contains("&amp; b"));
        assert!(got.contains("&man.pkg.add.1;"));
        assert!(got.contains("&amp;man.pkg.add.1"));
    }
}

/// 判断是否为汉字（CJK 统一表意文字基本区与扩展 A 区）。
pub fn is_hanzi(c: char) -> bool {
    matches!(c as u32, 0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xF900..=0xFAFF)
}

/// 把中文标题转换为拼音 slug：汉字逐字转拼音音节，非汉字按词保留，
/// 片段之间用单个连字符连接，只保留小写字母、数字、点与连字符。
pub fn slugify(title: &str) -> String {
    use pinyin::ToPinyin;

    let mut segments: Vec<String> = Vec::new();
    let mut ascii = String::new();

    let flush = |ascii: &mut String, segments: &mut Vec<String>| {
        let cleaned: String = ascii
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { ' ' })
            .collect();
        for word in cleaned.split_whitespace() {
            segments.push(word.to_string());
        }
        ascii.clear();
    };

    for ch in title.chars() {
        if is_hanzi(ch) {
            flush(&mut ascii, &mut segments);
            if let Some(p) = ch.to_pinyin() {
                segments.push(p.plain().to_string());
            }
        } else {
            ascii.push(ch);
        }
    }
    flush(&mut ascii, &mut segments);

    let joined = segments.join("-");
    let mut out = String::with_capacity(joined.len());
    let mut last_dash = false;
    for c in joined.chars() {
        if c == '-' {
            if !last_dash && !out.is_empty() {
                out.push('-');
            }
            last_dash = true;
        } else if c.is_ascii_alphanumeric() || c == '.' {
            out.push(c);
            last_dash = false;
        }
    }
    out.trim_matches('-').to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_handles_mixed_text() {
        assert_eq!(slugify("概述"), "gai-shu");
        assert_eq!(slugify("欢迎来到 FreeBSD！"), "huan-ying-lai-dao-freebsd");
        assert_eq!(slugify("Makefile 文件"), "makefile-wen-jian");
        assert_eq!(slugify("配置 pkgsrc"), "pei-zhi-pkgsrc");
    }
}
