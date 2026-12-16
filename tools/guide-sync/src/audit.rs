use anyhow::{Context, Result};
use quick_xml::events::Event;
use quick_xml::Reader;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// 单个源文件的审计结果。
#[derive(Debug, Clone, Serialize)]
pub struct FileAudit {
    pub name: String,
    pub size: u64,
    pub sha256: String,
    pub cvs_rev: String,
    pub cvs_date: String,
    pub cvs_author: String,
    pub sect1: usize,
    pub sect2: usize,
    pub sect3: usize,
}

/// 统计一个 XML 文件中的章节元素数量。
fn count_sections(text: &str) -> (usize, usize, usize) {
    let mut reader = Reader::from_str(text);
    reader.config_mut().trim_text(true);
    let (mut s1, mut s2, mut s3) = (0, 0, 0);
    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => match e.name().as_ref() {
                b"sect1" => s1 += 1,
                b"sect2" => s2 += 1,
                b"sect3" => s3 += 1,
                _ => {}
            },
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(_) => break,
        }
    }
    (s1, s2, s3)
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

/// 审计源目录下的全部源文件（`.xml`、`.ent` 与构建辅助文件）。
pub fn scan(source: &Path) -> Result<Vec<FileAudit>> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(source).with_context(|| format!("读取 {} 失败", source.display()))? {
        let path: PathBuf = entry?.path();
        if !path.is_file() {
            continue;
        }
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
        let bytes = std::fs::read(&path).with_context(|| format!("读取 {} 失败", path.display()))?;
        let text = String::from_utf8_lossy(&bytes);
        let header = crate::pin::parse_cvs_header(&text);
        let contains_chapter = text.contains("<chapter") || text.contains("<appendix");
        let sanitized = crate::util::sanitize_entities(&text);
        let (sect1, sect2, sect3) = if contains_chapter { count_sections(&sanitized) } else { (0, 0, 0) };
        files.push(FileAudit {
            name,
            size: bytes.len() as u64,
            sha256: sha256_hex(&bytes),
            cvs_rev: header.rev,
            cvs_date: header.date,
            cvs_author: header.author,
            sect1,
            sect2,
            sect3,
        });
    }
    files.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(files)
}

pub fn run(source: &Path, write: Option<&Path>, check: Option<&Path>, commit: Option<&str>) -> Result<()> {
    let files = scan(source)?;

    if let Some(path) = write {
        let pin = crate::pin::Pin {
            upstream: "NetBSD/pkgsrc".to_string(),
            commit: commit.unwrap_or_default().to_string(),
            files: files
                .iter()
                .map(|f| crate::pin::FilePin {
                    name: f.name.clone(),
                    size: f.size,
                    sha256: f.sha256.clone(),
                    cvs_rev: f.cvs_rev.clone(),
                })
                .collect(),
        };
        pin.save(path)?;
        println!("已写入 {}（{} 个文件）", path.display(), files.len());
    }

    if let Some(path) = check {
        let pin = crate::pin::Pin::load(path)?;
        let mut bad = 0usize;
        for expected in &pin.files {
            let Some(actual) = files.iter().find(|f| f.name == expected.name) else {
                println!("缺失: {}", expected.name);
                bad += 1;
                continue;
            };
            if actual.sha256 != expected.sha256 || actual.size != expected.size {
                println!(
                    "不一致: {} 期望 {} 字节 / {}…，实际 {} 字节 / {}…",
                    expected.name,
                    expected.size,
                    &expected.sha256[..16],
                    actual.size,
                    &actual.sha256[..16]
                );
                bad += 1;
            }
        }
        if bad > 0 {
            anyhow::bail!("{} 个文件与版本钉不一致", bad);
        }
        println!("版本钉校验通过：{} 个文件一致", pin.files.len());
    }

    println!();
    println!("| 源文件 | 修订 | 修订日期 | 字节 | SHA-256 | sect1 | sect2 | sect3 |");
    println!("| :--- | :---: | :---: | ---: | :--- | ---: | ---: | ---: |");
    for f in &files {
        println!(
            "| `{}` | {} | {} | {} | `{}` | {} | {} | {} |",
            f.name, f.cvs_rev, f.cvs_date, f.size, f.sha256, f.sect1, f.sect2, f.sect3
        );
    }
    let total: u64 = files.iter().map(|f| f.size).sum();
    let s1: usize = files.iter().map(|f| f.sect1).sum();
    let s2: usize = files.iter().map(|f| f.sect2).sum();
    let s3: usize = files.iter().map(|f| f.sect3).sum();
    println!();
    println!(
        "合计 {} 个 XML 文件、{} 字节、{} 个 sect1、{} 个 sect2、{} 个 sect3。",
        files.len(),
        total,
        s1,
        s2,
        s3
    );
    Ok(())
}
