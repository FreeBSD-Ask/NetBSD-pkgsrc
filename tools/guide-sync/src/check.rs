use anyhow::{Context, Result};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// 检查结果计数。
#[derive(Default)]
pub struct Report {
    pub errors: usize,
    pub entries: usize,
}

impl Report {
    fn error(&mut self, msg: impl AsRef<str>) {
        println!("错误: {}", msg.as_ref());
        self.errors += 1;
    }
}

/// 校验文件名只含小写字母、数字、点与连字符。
fn valid_file_name(name: &str) -> bool {
    let stem = name.trim_end_matches(".md");
    !stem.is_empty()
        && stem
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-')
}

/// 根目录的元文档允许大写，不受正文文件命名规则约束。
fn is_meta_doc(name: &str) -> bool {
    matches!(
        name,
        "README.md" | "CHANGELOG.md" | "AGENTS.md" | "SUMMARY.md" | "mu-lu.md" | "yi-zhe-shuo-ming.md"
    )
}

/// 从文件名前缀取节号，例如 `12.1.-ruan-jian-bao.md` → `12.1`。
fn number_prefix(name: &str) -> Option<String> {
    let stem = name.trim_end_matches(".md");
    stem.split(".-").next().map(ToString::to_string)
}

fn first_line(path: &Path) -> Result<String> {
    let text = crate::util::read_text(path)?;
    Ok(text.lines().next().unwrap_or_default().to_string())
}

/// 扫描 Markdown 中的外链图片，要求图片本地化。
fn scan_external_images(root: &Path, rep: &mut Report) -> Result<()> {
    for entry in walk(root)? {
        let text = crate::util::read_text(&entry)?;
        for (lineno, line) in text.lines().enumerate() {
            let mut rest = line;
            while let Some(pos) = rest.find("![") {
                let tail = &rest[pos..];
                if let Some(close) = tail.find("](") {
                    let target = &tail[close + 2..];
                    let target = target.split(')').next().unwrap_or_default().trim();
                    if target.starts_with("http://") || target.starts_with("https://") {
                        rep.error(format!(
                            "{}:{} 使用外链图片 `{}`，须下载到本地 assets/ 并改为相对路径",
                            entry.display(),
                            lineno + 1,
                            target
                        ));
                    }
                }
                rest = &rest[pos + 2..];
            }
            if line.contains("<img") && (line.contains("http://") || line.contains("https://")) {
                rep.error(format!(
                    "{}:{} 使用外链图片标签，须本地化",
                    entry.display(),
                    lineno + 1
                ));
            }
        }
    }
    Ok(())
}

/// 递归列出 Markdown 文件，跳过 `en/`、`tools/`、`.github/`、`target/` 与 `.work/`。
fn walk(root: &Path) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).with_context(|| format!("读取 {} 失败", dir.display()))? {
            let path = entry?.path();
            if path.is_dir() {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
                if matches!(name, "en" | "tools" | ".github" | "target" | ".work" | ".git" | "assets") {
                    continue;
                }
                stack.push(path);
            } else if path.extension().and_then(|e| e.to_str()) == Some("md") {
                out.push(path);
            }
        }
    }
    out.sort();
    Ok(out)
}

/// 从 `SUMMARY.md` 同步每个条目的 H1 到对应文件。
pub fn sync_headers(root: &Path, summary: &Path) -> Result<()> {
    let text = crate::util::read_text(summary)?;
    let mut changed = 0usize;
    let mut seen = 0usize;
    for line in text.lines() {
        let trimmed = line.trim();
        let Some(rest) = trimmed.strip_prefix("* [") else { continue };
        let Some(close) = rest.find("](") else { continue };
        let title = &rest[..close];
        let tail = &rest[close + 2..];
        let Some(end) = tail.rfind(')') else { continue };
        let rel = &tail[..end];
        let full = root.join(rel);
        if !full.exists() {
            println!("跳过不存在的文件：{rel}");
            continue;
        }
        seen += 1;
        let content = crate::util::read_text(&full)?;
        let heading = format!("# {title}");
        let lines: Vec<&str> = content.lines().collect();
        if lines.first().is_some_and(|l| l.trim_end() == heading) {
            continue;
        }
        let body_start = if lines.first().is_some_and(|l| l.starts_with('#')) { 1 } else { 0 };
        let mut out = String::new();
        out.push_str(&heading);
        out.push('\n');
        for l in lines.iter().skip(body_start) {
            out.push_str(l);
            out.push('\n');
        }
        std::fs::write(&full, out).with_context(|| format!("写入 {rel} 失败"))?;
        changed += 1;
        println!("更新 H1：{rel}");
    }
    println!("已检查 {} 个文件，更新 {} 个 H1。", seen, changed);
    Ok(())
}

/// 校验 `SUMMARY.md`、文件存在性、H1 一致性与源码覆盖。
pub fn run(root: &Path, summary: &Path, source: &Path) -> Result<()> {
    let text = crate::util::read_text(summary)?;
    let mut rep = Report::default();
    let mut numbers = BTreeSet::new();

    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("* [") {
            let Some(close) = rest.find("](") else {
                rep.error(format!("无法解析目录条目：{line}"));
                continue;
            };
            let title = &rest[..close];
            let tail = &rest[close + 2..];
            let Some(end) = tail.rfind(')') else {
                rep.error(format!("无法解析目录条目：{line}"));
                continue;
            };
            let path = &tail[..end];
            rep.entries += 1;

            let full = root.join(path);
            if !full.exists() {
                rep.error(format!("文件不存在：{path}"));
                continue;
            }
            let name = full.file_name().and_then(|n| n.to_str()).unwrap_or_default();
            if !valid_file_name(name) && !is_meta_doc(name) {
                rep.error(format!("文件名含非法字符：{path}"));
            }
            if let Some(number) = number_prefix(name)
                && number.contains('.')
                && number.chars().any(|c| c.is_ascii_digit())
            {
                numbers.insert(number.to_lowercase());
            }
            let heading = first_line(&full)?;
            let expected = format!("# {title}");
            if heading.trim_end() != expected {
                rep.error(format!(
                    "H1 与 SUMMARY 不一致：{path}\n  期望：{expected}\n  实际：{heading}"
                ));
            }
        }
    }

    let book = crate::structure::parse_book(source)?;
    let expected_numbers: BTreeSet<String> = book
        .sections()
        .filter(|(_, s)| s.level == 1)
        .map(|(_, s)| s.number.to_lowercase())
        .collect();
    for number in &expected_numbers {
        if !numbers.contains(number) {
            rep.error(format!("源文节 {number} 没有对应条目"));
        }
    }
    for number in &numbers {
        if !expected_numbers.contains(number) {
            rep.error(format!("条目 {number} 在源文中不存在"));
        }
    }

    scan_external_images(root, &mut rep)?;

    println!(
        "检查完成：{} 个条目，{} 个源文节，{} 个错误。",
        rep.entries,
        expected_numbers.len(),
        rep.errors
    );
    if rep.errors > 0 {
        anyhow::bail!("检查未通过");
    }
    Ok(())
}
