use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;
use std::path::Path;

use crate::structure::{Book, Chapter, ChapterKind};
use crate::util::slugify;

/// 中文序数，用于部分页文件名。
const PART_ORDINALS: [&str; 3] = ["yi", "er", "san"];
const PART_LABELS: [&str; 3] = ["一", "二", "三"];

/// 章目录名：`di-N-zhang-<slug>/`；附录目录名：`fu-lu-X-<slug>/`。
pub fn chapter_dir(ch: &Chapter, title: &str) -> String {
    let slug = slugify(title);
    match ch.kind {
        ChapterKind::Chapter => format!("di-{}-zhang-{}", ch.number, slug),
        ChapterKind::Appendix => format!("fu-lu-{}-{}", ch.number.to_lowercase(), slug),
    }
}

/// 章／附录的首页：`di-N-zhang-<slug>/index.md`、`fu-lu-X-<slug>/index.md`，
/// 用于承载源文中位于首个 `sect1` 之前的章首导语。
pub fn chapter_page(ch: &Chapter, title: &str) -> String {
    format!("{}/index.md", chapter_dir(ch, title))
}

/// 章／附录在 `SUMMARY.md` 中的显示标题。
fn chapter_label(ch: &Chapter, title: &str) -> String {
    match ch.kind {
        ChapterKind::Chapter => format!("第 {} 章 {}", ch.number, title),
        ChapterKind::Appendix => format!("附录 {} {}", ch.number, title),
    }
}

/// 部分页文件名：`di-yi-bu-fen-<slug>.md`。
pub fn part_file(index: usize, title: &str) -> String {
    format!("di-{}-bu-fen-{}.md", PART_ORDINALS[index], slugify(title))
}

/// 生成 `SUMMARY.md` 与正文骨架文件。
pub fn generate(
    book: &Book,
    titles: &BTreeMap<String, String>,
    out: &Path,
    create: bool,
) -> Result<()> {
    let mut missing: Vec<String> = Vec::new();
    let need = |id: &str, missing: &mut Vec<String>| {
        if !titles.contains_key(id) {
            missing.push(id.to_string());
        }
    };

    for part in &book.parts {
        need(&part.id, &mut missing);
    }
    for ch in &book.chapters {
        need(&ch.id, &mut missing);
        for section in &ch.sections {
            if section.level == 1 {
                need(&section.id, &mut missing);
            }
        }
    }
    if !missing.is_empty() {
        bail!(
            "titles 缺少 {} 个条目，先补齐再生成：\n{}",
            missing.len(),
            missing.join("\n")
        );
    }

    let mut lines: Vec<String> = Vec::new();
    lines.push("# Table of contents".to_string());
    lines.push(String::new());
    lines.push("* [pkgsrc 指南](README.md)".to_string());
    lines.push("* [编辑日志](CHANGELOG.md)".to_string());
    lines.push("* [译者说明与术语表](yi-zhe-shuo-ming.md)".to_string());
    lines.push("* [目录](mu-lu.md)".to_string());
    lines.push(String::new());

    // 先输出不属于任何部分的章（第 1 章）。
    for ch in book
        .chapters
        .iter()
        .filter(|c| c.kind == ChapterKind::Chapter && !book.parts.iter().any(|p| p.chapters.contains(&c.id)))
    {
        emit_chapter(&mut lines, ch, titles);
    }

    for (idx, part) in book.parts.iter().enumerate() {
        let title = &titles[&part.id];
        lines.push("***".to_string());
        lines.push(String::new());
        lines.push(format!("* [第{}部分：{}]({})", PART_LABELS[idx], title, part_file(idx, title)));
        lines.push(String::new());
        for id in &part.chapters {
            if let Some(ch) = book.chapter(id)
                && ch.kind == ChapterKind::Chapter
            {
                emit_chapter(&mut lines, ch, titles);
            }
        }
    }

    // 附录。
    for ch in book.chapters.iter().filter(|c| c.kind == ChapterKind::Appendix) {
        emit_chapter(&mut lines, ch, titles);
    }

    let mut summary = lines.join("\n");
    summary.push('\n');

    if create {
        for (idx, part) in book.parts.iter().enumerate() {
            let title = &titles[&part.id];
            let path = out
                .parent()
                .unwrap_or(Path::new("."))
                .join(part_file(idx, title));
            write_skeleton(&path, &format!("# 第{}部分：{}", PART_LABELS[idx], title))?;
        }
        for ch in &book.chapters {
            let title = &titles[&ch.id];
            let base = out.parent().unwrap_or(Path::new("."));
            let page = base.join(chapter_page(ch, title));
            write_skeleton(&page, &format!("# {}", chapter_label(ch, title)))?;
            let dir = base.join(chapter_dir(ch, title));
            for section in ch.sections.iter().filter(|s| s.level == 1) {
                let section_title = &titles[&section.id];
                let name = format!("{}.-{}.md", section.number.to_lowercase(), slugify(section_title));
                let path = dir.join(name);
                write_skeleton(&path, &format!("# {}.{}", section.number, section_title))?;
            }
        }
    }

    std::fs::write(out, summary).with_context(|| format!("写入 {} 失败", out.display()))?;
    Ok(())
}

fn emit_chapter(lines: &mut Vec<String>, ch: &Chapter, titles: &BTreeMap<String, String>) {
    let title = &titles[&ch.id];
    let dir = chapter_dir(ch, title);
    lines.push(format!(
        "* [{}]({})",
        chapter_label(ch, title),
        chapter_page(ch, title)
    ));
    for section in ch.sections.iter().filter(|s| s.level == 1) {
        let section_title = &titles[&section.id];
        let slug = slugify(section_title);
        lines.push(format!(
            "    * [{}.{}]({}/{number}.-{slug}.md)",
            section.number, section_title, dir, number = section.number.to_lowercase()
        ));
    }
    lines.push(String::new());
}

fn write_skeleton(path: &Path, heading: &str) -> Result<()> {
    if path.exists() {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, format!("{heading}\n\n")).with_context(|| format!("写入 {} 失败", path.display()))
}
