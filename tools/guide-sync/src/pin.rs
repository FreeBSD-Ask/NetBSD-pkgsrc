use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

/// 源文版本钉：一组文件的提交、大小与哈希。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Pin {
    pub upstream: String,
    pub commit: String,
    pub files: Vec<FilePin>,
}

/// 单个源文件的版本钉。
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FilePin {
    pub name: String,
    pub size: u64,
    pub sha256: String,
    #[serde(default)]
    pub cvs_rev: String,
}

impl Pin {
    pub fn load(path: &Path) -> Result<Self> {
        let text = crate::util::read_text(path)?;
        serde_json::from_str(&text).with_context(|| format!("解析 {} 失败", path.display()))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        std::fs::write(path, format!("{json}\n"))
            .with_context(|| format!("写入 {} 失败", path.display()))
    }
}

/// 源文件头部的 CVS 修订信息。
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CvsHeader {
    pub file: String,
    pub rev: String,
    pub date: String,
    pub author: String,
}

/// 从源文件文本中解析 `$NetBSD: name,v rev date time author Exp $`。
///
/// 兼容只有 `$NetBSD$` 占位符的文件，此时返回缺省值。
pub fn parse_cvs_header(text: &str) -> CvsHeader {
    let Some(start) = text.find("$NetBSD:") else {
        return CvsHeader::default();
    };
    let rest = &text[start + "$NetBSD:".len()..];
    let Some(end) = rest.find('$') else {
        return CvsHeader::default();
    };
    let fields: Vec<&str> = rest[..end].split_whitespace().collect();
    CvsHeader {
        file: fields
            .first()
            .map_or_else(String::new, |s| s.split(',').next().unwrap_or(s).to_string()),
        rev: fields.get(1).map_or_else(String::new, |s| (*s).to_string()),
        date: fields.get(2).map_or_else(String::new, |s| (*s).to_string()),
        author: fields.get(4).map_or_else(String::new, |s| (*s).to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_revision_header() {
        let text = "<!-- $NetBSD: build.xml,v 1.93 2026/02/08 09:42:35 wiz Exp $ -->";
        let h = parse_cvs_header(text);
        assert_eq!(h.file, "build.xml");
        assert_eq!(h.rev, "1.93");
        assert_eq!(h.date, "2026/02/08");
        assert_eq!(h.author, "wiz");
    }

    #[test]
    fn parses_empty_placeholder() {
        let h = parse_cvs_header("<!-- $NetBSD$ -->");
        assert_eq!(h, CvsHeader::default());
    }
}
