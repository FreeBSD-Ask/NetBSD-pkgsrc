# 编辑日志

- 2026.12.16 完成项目立项与骨架：
  - 确认八项决策（节级一文件、发布后议、全译、Q-A 严格、专名保留、手动触发的上游检测、复用同系列 AGENTS.md 骨架、单人 + 独立审阅 agent），记录于 `.work/brief/inquiry.md` 与 `.work/brief/translation-brief.md`。
  - 按钉定提交 `875dbc2057fdcbea95d3758606228e05a7c86d24`（2026-08-03）取回 pkgsrc 指南源文 39 个文件，存入 `en/doc/guide/files/`，逐个以 git blob 哈希核验通过。
  - 生成 `source-pin.json`（39 个文件的大小与 SHA-256 及逐文件 CVS 修订号）。
  - 解析 DocBook 结构：3 部分、28 章、6 附录、142 个 `sect1`、139 个 `sect2`、45 个 `sect3`。
  - 登记源文缺陷两处：`fixes.xml` 中 `&man.pkg.add.1` 与 `&man.pkg.summary.5` 漏写分号；DocBook 构建容错可渲染，本译文按 `pkg_add(1)`、`pkg_summary(5)` 处理。
  - 登记源文被注释的小节一处：`infr.design.xml` 中 `infr.intro`（26.0 Introduction）处于注释内，不属正文，不译。
  - 译出全部章、节、部分标题（179 项），生成 `SUMMARY.md` 与 142 个节文件骨架、3 个部分页，以及 3 个无小节的章页与附录 E 页。
  - 建立术语表 `yi-zhe-shuo-ming.md`，建立 `AGENTS.md` 与 `guide-sync` 维护工具。

- 2026.12.16 完成第 21 章（全书最后一部分）初译：21.1 一般操作（含 SUBST 框架）、21.2 fetch 阶段、21.3 configure 阶段、21.4 编程语言、21.5 build 阶段、21.6 install 阶段、21.7 标记有问题的软件包。至此 142 个节文件与 34 个章／附录首页全部有正文。
- 2026.12.16 登记源文缺陷（翻译时按语义修正，不改事实）：
  - `fixes.xml` 中 `&man.pkg.add.1` 与 `&man.pkg.summary.5` 漏写分号（DocBook 构建可容错）。
  - `infr.design.xml` 的 `infr.intro` 整节处于 XML 注释内，不属正文。
  - `bulk.xml` 第 8.6.5 节原文括号未闭合。
  - `fixes.xml` 第 21.2.3 节称“三种方法”，实际列出四种（带标签发行版、首次发布前提交、发行后提交、发行版）。
  - `submit.xml` 第 23.8 节第 7 步与第 11 步引用“第 5 步”，实为第 6 步；译文按第 6 步处理。
  - `pkginstall.xml` 第 20.3.1 节把启动脚本的自动复制写成“config files”。
  - `fixes.xml` 第 21.5.3.1 节第二处 grep 示例行重复提示符（源文为 `&uprompt; $ grep`，渲染成 `$ $ grep`），译文按单个 `$` 处理。
- 2026.12.16 首轮审校（P4/P5）：修正相对链接（第 1、2、11 章）、补回缺失的 man 页与缺陷报告链接、统一术语（软件包管理器、示例、设置、二进制软件包）、修正第 14.2 节小节编号层级。
