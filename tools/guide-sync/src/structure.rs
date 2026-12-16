use anyhow::{bail, Context, Result};
use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use serde::Serialize;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// 章与附录的区分依据源文件根元素。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ChapterKind {
    Chapter,
    Appendix,
}

/// 一个 `sect1`／`sect2`／`sect3` 小节。
#[derive(Debug, Clone, Serialize)]
pub struct Section {
    pub level: u8,
    pub number: String,
    pub id: String,
    pub title: String,
}

/// 一章或一个附录。
#[derive(Debug, Clone, Serialize)]
pub struct Chapter {
    pub kind: ChapterKind,
    pub number: String,
    pub file: String,
    pub id: String,
    pub title: String,
    pub sections: Vec<Section>,
}

/// 一个部分（part）。
#[derive(Debug, Clone, Serialize)]
pub struct Part {
    pub id: String,
    pub title: String,
    pub chapters: Vec<String>,
}

/// 全书结构。
#[derive(Debug, Clone, Serialize)]
pub struct Book {
    pub parts: Vec<Part>,
    pub chapters: Vec<Chapter>,
    /// 不属于任何部分的章（第 1 章）与全部附录，按源文顺序排列的 id。
    pub standalone: Vec<String>,
}

impl Book {
    pub fn chapter(&self, id: &str) -> Option<&Chapter> {
        self.chapters.iter().find(|c| c.id == id)
    }

    /// 正文中的节文件总数（`sect1` 数量）。
    pub fn section_count(&self) -> usize {
        self.chapters
            .iter()
            .map(|c| c.sections.iter().filter(|s| s.level == 1).count())
            .sum()
    }

    /// 全部节，按文档顺序。
    pub fn sections(&self) -> impl Iterator<Item = (&Chapter, &Section)> {
        self.chapters
            .iter()
            .flat_map(|c| c.sections.iter().map(move |s| (c, s)))
    }
}

/// 解析 `chapters.ent`，得到实体名（不含 `chap.`）到文件名的映射。
pub fn chapter_entities(source: &Path) -> Result<BTreeMap<String, String>> {
    let text = crate::util::read_text(&source.join("chapters.ent"))?;
    let mut map = BTreeMap::new();
    for line in text.lines() {
        let line = line.trim();
        if !line.starts_with("<!ENTITY") {
            continue;
        }
        let Some(name) = line.split_whitespace().nth(1) else { continue };
        if !name.starts_with("chap.") {
            continue;
        }
        let rest = &line[line.find("SYSTEM").unwrap_or(line.len())..];
        let Some(q1) = rest.find('"') else { continue };
        let Some(q2) = rest[q1 + 1..].find('"') else { continue };
        let file = &rest[q1 + 1..q1 + 1 + q2];
        map.insert(name.trim_start_matches("chap.").to_string(), file.to_string());
    }
    Ok(map)
}

/// 解析 `pkgsrc.xml` 的装配顺序：不属于任何部分的实体、三个部分及其章节实体。
pub fn book_order(source: &Path) -> Result<(Vec<String>, Vec<Part>)> {
    let text = crate::util::read_text(&source.join("pkgsrc.xml"))?;
    let mut standalone: Vec<String> = Vec::new();
    let mut parts: Vec<Part> = Vec::new();
    let mut current: Option<Part> = None;
    let mut awaiting_title = false;

    for line in text.lines() {
        if current.is_none()
            && let Some(pos) = line.find("<part ")
            && let Some(id_start) = line[pos..].find("id=\"")
        {
            let from = pos + id_start + "id=\"".len();
            let to = line[from..].find('"').map_or(line.len(), |p| from + p);
            current = Some(Part {
                id: line[from..to].to_string(),
                title: String::new(),
                chapters: Vec::new(),
            });
            awaiting_title = true;
        }

        if let Some(part) = current.as_mut()
            && part.title.is_empty()
        {
            if awaiting_title
                && let Some(pos) = line.find("<title")
            {
                if let Some(inner_start) = line[pos..].find('>') {
                    let from = pos + inner_start + 1;
                    if let Some(end) = line[from..].find("</title>") {
                        part.title = clean_title(&line[from..from + end]);
                        awaiting_title = false;
                    } else {
                        part.title = clean_title(&line[from..]);
                    }
                }
            } else if !awaiting_title {
                // 标题已跨行累积，继续拼接到本行含 </title> 的位置。
                if let Some(end) = line.find("</title>") {
                    let more = clean_title(&line[..end]);
                    if !more.is_empty() {
                        if !part.title.is_empty() {
                            part.title.push(' ');
                        }
                        part.title.push_str(&more);
                    }
                    part.title = crate::util::squeeze_ws(&part.title);
                }
            }
        }

        for name in entity_names(line) {
            match current.as_mut() {
                Some(part) => part.chapters.push(name),
                None => standalone.push(name),
            }
        }

        if line.contains("</part>")
            && let Some(part) = current.take()
        {
            parts.push(part);
        }
    }

    for part in &parts {
        if part.title.is_empty() {
            bail!("部分 {} 的标题为空，pkgsrc.xml 结构可能已变化", part.id);
        }
    }

    Ok((standalone, parts))
}

/// 抽取一行中全部 `&chap.xxx;` 的实体名（去掉 `chap.` 前缀）。
fn entity_names(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(pos) = rest.find("&chap.") {
        let from = pos + "&chap.".len();
        let Some(end) = rest[from..].find(';') else { break };
        out.push(rest[from..from + end].to_string());
        rest = &rest[from + end..];
    }
    out
}

/// 去掉标题内的标签、压缩空白。
fn clean_title(raw: &str) -> String {
    let mut out = String::new();
    let mut depth = 0usize;
    for ch in raw.chars() {
        match ch {
            '<' => depth += 1,
            '>' if depth > 0 => depth -= 1,
            _ if depth == 0 => out.push(ch),
            _ => {}
        }
    }
    crate::util::squeeze_ws(&out)
}

/// 读取单个章节源文件，返回类型、id、标题与原始小节序列（未编号）。
fn parse_chapter_file(path: &Path) -> Result<(ChapterKind, String, String, Vec<(u8, String, String)>)> {
    let text = crate::util::sanitize_entities(&crate::util::read_text(path)?);
    let mut reader = Reader::from_str(&text);
    reader.config_mut().trim_text(false);

    let mut kind: Option<ChapterKind> = None;
    let mut chapter_id = String::new();
    let mut chapter_title = String::new();
    let mut root_title_seen = false;
    let mut sections: Vec<(u8, String, String)> = Vec::new();
    let mut pending_section: Option<usize> = None;
    let mut title_target: Option<Target> = None;
    let mut title_depth = 0u32;
    let mut title_buf = String::new();

    loop {
        match reader.read_event() {
            Ok(Event::Start(e)) => {
                let name = e.name();
                let local = name.as_ref();
                match local {
                    b"chapter" => {
                        kind = Some(ChapterKind::Chapter);
                        chapter_id = attr_value(&e, b"id", &reader);
                    }
                    b"appendix" => {
                        kind = Some(ChapterKind::Appendix);
                        chapter_id = attr_value(&e, b"id", &reader);
                    }
                    b"sect1" | b"sect2" | b"sect3" => {
                        let level = match local {
                            b"sect1" => 1,
                            b"sect2" => 2,
                            _ => 3,
                        };
                        sections.push((level, attr_value(&e, b"id", &reader), String::new()));
                        pending_section = Some(sections.len() - 1);                    }
                    b"title" => {
                        if title_depth == 0 {
                            title_target = if let Some(idx) = pending_section.take() {
                                Some(Target::Section(idx))
                            } else if root_title_seen {
                                None
                            } else {
                                root_title_seen = true;
                                Some(Target::Root)
                            };
                            title_buf.clear();
                        }
                        title_depth += 1;
                    }
                    _ => {
                        if title_depth > 0 {
                            title_depth += 1;
                        }
                    }
                }
            }
            Ok(Event::End(e)) => {
                let name = e.name();
                let local = name.as_ref();
                if local == b"title" && title_depth > 0 {
                    title_depth -= 1;
                    if title_depth == 0 {
                        let title = crate::util::squeeze_ws(&title_buf);
                        match title_target.take() {
                            Some(Target::Root) => chapter_title = title,
                            Some(Target::Section(idx)) => {
                                if let Some(s) = sections.get_mut(idx) {
                                    s.2 = title;
                                }
                            }
                            None => {}
                        }
                        title_buf.clear();
                    }
                } else if title_depth > 0 {
                    title_depth -= 1;
                }
            }
            Ok(Event::Text(t)) if title_depth > 0 => {
                let decoded = t.decode().context("解码标题文本失败")?;
                let unescaped = quick_xml::escape::unescape(&decoded)
                    .map_or_else(|_| decoded.to_string(), std::borrow::Cow::into_owned);
                title_buf.push_str(&unescaped);
            }
            Ok(Event::CData(t)) if title_depth > 0 => {
                title_buf.push_str(&t.decode().context("解码 CDATA 失败")?);
            }
            Ok(Event::GeneralRef(r)) if title_depth > 0 => {
                let name = r.decode().context("解码实体名失败")?;
                title_buf.push_str(&crate::util::entity_text(&name));
            }
            Ok(Event::Eof) => break,
            Ok(_) => {}
            Err(e) => bail!("解析 {} 失败: {e}", path.display()),
        }
    }

    let kind = kind.with_context(|| format!("{} 不是 chapter 或 appendix", path.display()))?;
    Ok((kind, chapter_id, chapter_title, sections))
}

enum Target {
    Root,
    Section(usize),
}

fn attr_value(e: &BytesStart<'_>, key: &[u8], reader: &Reader<&[u8]>) -> String {
    e.try_get_attribute(key)
        .ok()
        .flatten()
        .and_then(|a| a.decode_and_unescape_value(reader.decoder()).ok())
        .map_or_else(String::new, |v| v.into_owned())
}

/// 解析全书：装配顺序 + 各章结构 + 自动编号。
pub fn parse_book(source: &Path) -> Result<Book> {
    let entities = chapter_entities(source)?;
    let (standalone, parts) = book_order(source)?;

    let mut chapters: BTreeMap<String, Chapter> = BTreeMap::new();
    let parse_one = |entity: &str, chapters: &mut BTreeMap<String, Chapter>| -> Result<()> {
        let file = entities
            .get(entity)
            .with_context(|| format!("chapters.ent 中没有实体 chap.{entity}"))?
            .clone();
        let path: PathBuf = source.join(&file);
        let (kind, id, title, raw_sections) = parse_chapter_file(&path)?;
        let key = if id.is_empty() { entity.to_string() } else { id.clone() };
        chapters.insert(
            key.clone(),
            Chapter {
                kind,
                number: String::new(),
                file,
                id: key,
                title,
                sections: raw_sections
                    .into_iter()
                    .map(|(level, id, title)| Section {
                        level,
                        number: String::new(),
                        id,
                        title,
                    })
                    .collect(),
            },
        );
        Ok(())
    };

    for entity in &standalone {
        parse_one(entity, &mut chapters)?;
    }

    let mut resolved_parts = Vec::new();
    for part in &parts {
        let mut ids = Vec::new();
        for entity in &part.chapters {
            parse_one(entity, &mut chapters)?;
            let file = &entities[entity];
            let id = chapters
                .values()
                .find(|c| &c.file == file)
                .map(|c| c.id.clone())
                .with_context(|| format!("找不到 {file} 对应的章"))?;
            ids.push(id);
        }
        resolved_parts.push(Part {
            id: part.id.clone(),
            title: part.title.clone(),
            chapters: ids,
        });
    }

    // 按文档顺序编号：先独立章与各部分章（第 1–28 章），再附录（A–F）。
    let mut ordered_ids: Vec<String> = Vec::new();
    for entity in &standalone {
        if let Some(file) = entities.get(entity)
            && let Some(ch) = chapters.values().find(|c| &c.file == file)
            && ch.kind == ChapterKind::Chapter
        {
            ordered_ids.push(ch.id.clone());
        }
    }
    for part in &resolved_parts {
        for id in &part.chapters {
            ordered_ids.push(id.clone());
        }
    }
    for entity in &standalone {
        if let Some(file) = entities.get(entity)
            && let Some(ch) = chapters.values().find(|c| &c.file == file)
            && ch.kind == ChapterKind::Appendix
        {
            ordered_ids.push(ch.id.clone());
        }
    }

    let mut chapter_no = 0u32;
    let mut appendix_no = 0u8;
    for id in &ordered_ids {
        let Some(ch) = chapters.get(id) else { continue };
        let number = match ch.kind {
            ChapterKind::Chapter => {
                chapter_no += 1;
                chapter_no.to_string()
            }
            ChapterKind::Appendix => {
                appendix_no += 1;
                ((b'A' + appendix_no - 1) as char).to_string()
            }
        };
        if let Some(ch) = chapters.get_mut(id) {
            ch.number = number;
        }
    }

    // 小节编号。
    for ch in chapters.values_mut() {
        let mut counters = [0u32; 4];
        for section in &mut ch.sections {
            let level = section.level as usize;
            counters[level] += 1;
            for deeper in (level + 1)..=3 {
                counters[deeper] = 0;
            }
            let mut number = ch.number.clone();
            for c in counters.iter().take(level + 1).skip(1) {
                number.push('.');
                number.push_str(&c.to_string());
            }
            section.number = number;
        }
    }

    let chapters: Vec<Chapter> = ordered_ids
        .iter()
        .filter_map(|id| chapters.get(id).cloned())
        .collect();

    Ok(Book {
        parts: resolved_parts,
        chapters,
        standalone: Vec::new(),
    })
}
