use anyhow::{bail, Context, Result};
use serde_json::Value;
use std::io::Read;
use std::path::Path;
use std::time::Duration;
use url::Url;

/// 允许访问的主机白名单。每次请求前校验协议与主机，拒绝环回、私有与保留地址。
const ALLOWED_HOSTS: [&str; 3] = ["cdn.jsdelivr.net", "raw.githubusercontent.com", "api.github.com"];

fn validated(url: &str) -> Result<Url> {
    let parsed = Url::parse(url).with_context(|| format!("无法解析 URL：{url}"))?;
    if parsed.scheme() != "https" {
        bail!("只允许 https：{url}");
    }
    let host = parsed.host_str().context("URL 缺少主机名")?;
    if !ALLOWED_HOSTS.contains(&host) {
        bail!("主机 {host} 不在白名单内");
    }
    if host == "localhost" || host.starts_with("127.") || host.starts_with("::") {
        bail!("拒绝本地地址：{host}");
    }
    Ok(parsed)
}

fn get(url: &str, accept: Option<&str>) -> Result<Vec<u8>> {
    let parsed = validated(url)?;
    let tls = native_tls::TlsConnector::new().context("初始化 TLS 连接器失败")?;
    let agent = ureq::AgentBuilder::new()
        .timeout(Duration::from_secs(120))
        .tls_connector(std::sync::Arc::new(tls))
        .build();
    let mut req = agent
        .get(parsed.as_str())
        .set("User-Agent", "guide-sync/0.1 (+https://github.com/FreeBSD-Ask/NetBSD-pkgsrc)");
    if let Some(a) = accept {
        req = req.set("Accept", a);
    }
    let resp = req.call().with_context(|| format!("请求失败：{url}"))?;
    let mut buf = Vec::new();
    resp.into_reader().read_to_end(&mut buf)?;
    Ok(buf)
}

fn candidates(upstream: &str, commit: &str, name: &str) -> Vec<(String, Option<&'static str>)> {
    vec![
        (
            format!("https://cdn.jsdelivr.net/gh/{upstream}@{commit}/doc/guide/files/{name}"),
            None,
        ),
        (
            format!("https://raw.githubusercontent.com/{upstream}/{commit}/doc/guide/files/{name}"),
            None,
        ),
        (
            format!("https://api.github.com/repos/{upstream}/contents/doc/guide/files/{name}?ref={commit}"),
            Some("application/vnd.github.raw"),
        ),
    ]
}

/// 按版本钉取回全部源文件，逐个校验 SHA-256。
pub fn fetch(pin: &crate::pin::Pin, dest: &Path) -> Result<()> {
    std::fs::create_dir_all(dest)?;
    let mut failures = 0usize;
    for file in &pin.files {
        let mut saved = false;
        for (url, accept) in candidates(&pin.upstream, &pin.commit, &file.name) {
            match get(&url, accept) {
                Ok(bytes) => {
                    let hash = crate::audit::sha256_hex(&bytes);
                    if hash != file.sha256 {
                        println!("哈希不符，重试下一来源：{}（{}…）", file.name, &hash[..16]);
                        continue;
                    }
                    std::fs::write(dest.join(&file.name), &bytes)
                        .with_context(|| format!("写入 {} 失败", file.name))?;
                    saved = true;
                    break;
                }
                Err(e) => println!("来源失败：{e:#}"),
            }
        }
        if !saved {
            println!("取源失败：{}", file.name);
            failures += 1;
        }
    }
    if failures > 0 {
        bail!("{failures} 个文件取回失败");
    }
    println!("取源完成：{} 个文件全部校验通过", pin.files.len());
    Ok(())
}

/// 查询上游 `doc/guide/files` 的最新提交，与版本钉比较。
pub fn upstream_changed(pin: &crate::pin::Pin) -> Result<bool> {
    let url = format!(
        "https://api.github.com/repos/{}/commits?path=doc/guide/files&per_page=10",
        pin.upstream
    );
    let body = get(&url, Some("application/vnd.github+json"))?;
    let json: Value = serde_json::from_slice(&body).context("解析 GitHub 提交列表失败")?;
    let list = json.as_array().context("提交列表不是数组")?;
    if list.is_empty() {
        bail!("上游没有返回任何提交");
    }
    println!("上游 doc/guide/files 最近提交：");
    for item in list.iter().take(10) {
        let sha = item["sha"].as_str().unwrap_or_default();
        let date = item["commit"]["author"]["date"].as_str().unwrap_or_default();
        let message = item["commit"]["message"].as_str().unwrap_or_default().lines().next().unwrap_or_default();
        let mark = if sha == pin.commit { "← 当前钉定" } else { "" };
        println!("  {} {} {}{}", &sha[..sha.len().min(12)], date, message, mark);
    }
    let latest = list[0]["sha"].as_str().unwrap_or_default();
    let changed = latest != pin.commit;
    if changed {
        println!(
            "\n上游已变化：最新提交 {latest}，当前钉定 {}。按 AGENTS.md 的同步流程取源并更新版本钉。",
            pin.commit
        );
    } else {
        println!("\n上游无变化，版本钉仍为 {}.", pin.commit);
    }
    Ok(changed)
}
