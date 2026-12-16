mod audit;
mod check;
mod fetch;
mod pin;
mod structure;
mod summary;
mod util;

use anyhow::Context;
use clap::{Parser, Subcommand};
use std::collections::BTreeMap;
use std::path::PathBuf;

#[derive(Parser)]
#[command(
    name = "guide-sync",
    version,
    about = "pkgsrc 指南中译项目的源文审计、结构核对与目录生成工具"
)]
struct Cli {
    /// 源文归档目录
    #[arg(long, global = true, default_value = "en/doc/guide/files")]
    source: PathBuf,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 审计源文件：修订号、大小、SHA-256 与小节数量
    Audit {
        /// 写入版本钉 JSON
        #[arg(long)]
        write_pin: Option<PathBuf>,
        /// 按版本钉校验
        #[arg(long)]
        check_pin: Option<PathBuf>,
        /// 写入版本钉时记录的提交哈希
        #[arg(long)]
        commit: Option<String>,
    },
    /// 解析章节结构并编号
    Structure {
        /// 输出 JSON
        #[arg(long)]
        json: bool,
        /// 输出待翻译标题清单（TSV：id、编号、源文件、英文标题）
        #[arg(long)]
        catalog: bool,
    },
    /// 由标题清单生成 SUMMARY.md 与正文骨架
    Summary {
        /// 标题清单 JSON：{"id": "中文标题"}
        titles: PathBuf,
        /// 输出路径
        #[arg(long, default_value = "SUMMARY.md")]
        out: PathBuf,
        /// 同时创建缺失的正文文件骨架
        #[arg(long)]
        create: bool,
        /// 同时生成目录副本（首行改为“# 目录”）
        #[arg(long)]
        mulu: Option<PathBuf>,
    },
    /// 输出 id → 相对路径映射，用于解析 DocBook 交叉引用
    Paths {
        /// 标题清单 JSON
        titles: PathBuf,
    },
    /// 由帮助主题清单生成附录 E 正文
    HelpTopics {
        /// 主题清单（每行一个，`#` 开头为注释）
        input: PathBuf,
        /// 输出文件
        out: PathBuf,
    },
    /// 校验 SUMMARY、文件、H1 与源文覆盖
    Check {
        /// 目录文件
        #[arg(long, default_value = "SUMMARY.md")]
        summary: PathBuf,
    },
    /// 从 SUMMARY.md 同步各文件 H1
    SyncHeaders {
        /// 目录文件
        #[arg(long, default_value = "SUMMARY.md")]
        summary: PathBuf,
    },
    /// 按版本钉取回源文件并校验 SHA-256
    Fetch {
        /// 版本钉 JSON
        #[arg(long, default_value = "source-pin.json")]
        pin: PathBuf,
        /// 归档目录，默认取 --source
        #[arg(long)]
        dest: Option<PathBuf>,
    },
    /// 比较上游最新提交与版本钉（手动触发）
    Upstream {
        /// 版本钉 JSON
        #[arg(long, default_value = "source-pin.json")]
        pin: PathBuf,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Command::Audit { write_pin, check_pin, commit } => {
            audit::run(&cli.source, write_pin.as_deref(), check_pin.as_deref(), commit.as_deref())?;
        }
        Command::Structure { json, catalog } => {
            let book = structure::parse_book(&cli.source)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&book)?);
            } else if catalog {
                for part in &book.parts {
                    println!("{}\t{}\t\t{}", part.id, part.id, part.title);
                }
                for ch in &book.chapters {
                    println!("{}\t{}\t{}\t{}", ch.id, ch.number, ch.file, ch.title);
                    for section in ch.sections.iter().filter(|s| s.level == 1) {
                        println!("{}\t{}\t{}\t{}", section.id, section.number, ch.file, section.title);
                    }
                }
            } else {
                print_human(&book);
            }
        }
        Command::Paths { titles } => {
            let titles: BTreeMap<String, String> = serde_json::from_str(&util::read_text(&titles)?)?;
            let book = structure::parse_book(&cli.source)?;
            for (idx, part) in book.parts.iter().enumerate() {
                let title = &titles[&part.id];
                println!("{}\t{}\t{}", part.id, summary::part_file(idx, title), part.title);
            }
            for ch in &book.chapters {
                let title = &titles[&ch.id];
                let dir = summary::chapter_dir(ch, title);
                let chapter_path = summary::chapter_page(ch, title);
                println!("{}\t{}\t{}", ch.id, chapter_path, ch.number);
                let mut current = String::new();
                for s in &ch.sections {
                    if s.level == 1 {
                        current = format!("{}/{number}.-{slug}.md", dir, number = s.number.to_lowercase(), slug = util::slugify(&titles[&s.id]));
                    }
                    println!("{}\t{}\t{}", s.id, current, s.number);
                }
            }
        }
        Command::HelpTopics { input, out } => {
            let text = util::read_text(&input)?;
            let topics: Vec<&str> = text
                .lines()
                .map(str::trim)
                .filter(|l| !l.is_empty() && !l.starts_with("# "))
                .collect();
            if topics.is_empty() {
                anyhow::bail!("{} 中没有主题", input.display());
            }
            let mut body = String::new();
            body.push_str("# 附录 E 帮助主题\n\n");
            body.push_str("运行 `bmake help topic=:index` 时，会列出以下全部帮助主题。\n\n");
            body.push_str("> **说明**\n>\n");
            body.push_str(
                "> 本清单由上游在生成 HTML 时按当时的 pkgsrc 填写（源文占位符为 `@help_topics@`）。\
                 主题名均为标识符，不译；清单按钉定版本的渲染结果收录。\n\n",
            );
            body.push_str("| 主题 | 主题 | 主题 |\n| :--- | :--- | :--- |\n");
            for chunk in topics.chunks(3) {
                body.push('|');
                for i in 0..3 {
                    match chunk.get(i) {
                        Some(t) => {
                            body.push(' ');
                            body.push_str(t);
                            body.push_str(" |");
                        }
                        None => body.push_str(" |"),
                    }
                }
                body.push('\n');
            }
            std::fs::write(&out, body).with_context(|| format!("写入 {} 失败", out.display()))?;
            println!("已写入 {}（{} 个主题）", out.display(), topics.len());
        }
        Command::Summary { titles, out, create, mulu } => {
            let titles: BTreeMap<String, String> = serde_json::from_str(&util::read_text(&titles)?)?;
            let book = structure::parse_book(&cli.source)?;
            summary::generate(&book, &titles, &out, create)?;
            println!("已生成 {}", out.display());
            if let Some(mulu_path) = mulu {
                let text = util::read_text(&out)?;
                let mut lines: Vec<&str> = text.lines().collect();
                if !lines.is_empty() && lines[0].trim() == "# Table of contents" {
                    lines[0] = "# 目录";
                }
                let mut content = lines.join("\n");
                content.push('\n');
                std::fs::write(&mulu_path, content)
                    .with_context(|| format!("写入 {} 失败", mulu_path.display()))?;
                println!("已生成 {}", mulu_path.display());
            }
        }
        Command::Check { summary } => {
            check::run(PathBuf::from(".").as_path(), &summary, &cli.source)?;
        }
        Command::SyncHeaders { summary } => {
            check::sync_headers(PathBuf::from(".").as_path(), &summary)?;
        }
        Command::Fetch { pin, dest } => {
            let pin = pin::Pin::load(&pin)?;
            let dest = dest.unwrap_or_else(|| cli.source.clone());
            fetch::fetch(&pin, &dest)?;
        }
        Command::Upstream { pin } => {
            let pin = pin::Pin::load(&pin)?;
            if fetch::upstream_changed(&pin)? {
                std::process::exit(3);
            }
        }
    }
    Ok(())
}

fn print_human(book: &structure::Book) {
    let mut chapter_only: Vec<&structure::Chapter> = Vec::new();
    for part in &book.parts {
        println!("第 {} 部分：{}（{} 章）", part.id, part.title, part.chapters.len());
        for id in &part.chapters {
            if let Some(ch) = book.chapter(id) {
                chapter_only.push(ch);
            }
        }
    }
    let standalone: Vec<&structure::Chapter> = book
        .chapters
        .iter()
        .filter(|c| {
            c.kind == structure::ChapterKind::Chapter
                && !book.parts.iter().any(|p| p.chapters.contains(&c.id))
        })
        .collect();
    let appendices: Vec<&structure::Chapter> = book
        .chapters
        .iter()
        .filter(|c| c.kind == structure::ChapterKind::Appendix)
        .collect();

    println!();
    for ch in standalone.iter().chain(chapter_only.iter()).chain(appendices.iter()) {
        let s1 = ch.sections.iter().filter(|s| s.level == 1).count();
        let s2 = ch.sections.iter().filter(|s| s.level == 2).count();
        let s3 = ch.sections.iter().filter(|s| s.level == 3).count();
        println!(
            "{:>3}  {:<28} sect1={:<3} sect2={:<3} sect3={:<3} {}",
            ch.number, ch.id, s1, s2, s3, ch.title
        );
    }
    println!();
    println!(
        "合计：{} 章、{} 个附录、{} 个节文件（sect1）、{} 个 sect2、{} 个 sect3。",
        chapter_only.len() + standalone.len(),
        appendices.len(),
        book.section_count(),
        book.chapters.iter().map(|c| c.sections.iter().filter(|s| s.level == 2).count()).sum::<usize>(),
        book.chapters.iter().map(|c| c.sections.iter().filter(|s| s.level == 3).count()).sum::<usize>()
    );
}
