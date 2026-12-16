# 第 14 章 从零创建新的 pkgsrc 软件包

当你发现某个软件包尚未进入 pkgsrc 时，多半会有一个可下载源码的 URL。从这个 URL 出发，创建软件包只需几个步骤。

1. 在 **mk.conf** 中设置 `PKG_DEVELOPER=yes`，以启用基本质量检查。
2. 安装 **meta-pkgs/pkg_developer** 软件包，它会安装 `url2pkg`、`pkglint`、`pkgvi` 与 `mkpatches` 等工具：

```sh
$ cd /usr/pkgsrc
$ (cd meta-pkgs/pkg_developer && bmake update)
```

3. 选择一个顶层目录作为放置软件包的分类。也可以创建自己的目录（例如名为 **local** 的目录）。切换到该分类目录：

```sh
$ cd category
```

4. 运行 `url2pkg` 程序，把分发文件的 URL（多数情况下是 **.tar.gz** 文件）作为参数传入。它会下载分发文件，并根据分发文件的内容创建软件包所需的文件：

```sh
$ url2pkg https://www.example.org/packages/package-1.0.tar.gz
```

5. 检查解压出的文件，确定软件包的依赖。理想情况下，这些信息会在某个 **README** 文件中提到，但情况可能不同。对每个依赖，查明它在 pkgsrc 中的位置；如果该目录中有名为 **buildlink3.mk** 的文件，就在软件包 **Makefile** 的最后一行之前加入一行来引入该文件。如果 **buildlink3.mk** 文件不存在，必须先创建它。**buildlink3.mk** 文件确保提供该软件包的头文件和库。

   如果你只需要依赖软件包中的二进制文件，请在 Makefile 中加入一行 `DEPENDS`，指定依赖的版本以及在 pkgsrc 中的位置。该行应放在第三段。如果依赖只在构建软件包时需要，而使用软件包时不需要，请使用 `TOOL_DEPENDS` 或 `BUILD_DEPENDS` 而不是 `DEPENDS`。`TOOL_DEPENDS` 与 `BUILD_DEPENDS` 的区别出现在交叉编译时：`TOOL_DEPENDS` 是*原生*软件包，即为构建软件包所在平台构建的软件包；`BUILD_DEPENDS` 是*目标*软件包，即为软件包所针对平台构建的软件包。还有 `TEST_DEPENDS`，它指定仅用于在原生平台上使用上游项目自带测试套件测试所构建软件包的依赖。你的软件包可能如下所示：

```sh
[...]

TOOL_DEPENDS+=  libxslt-[0-9]*:../../textproc/libxslt
DEPENDS+=       screen-[0-9]*:../../misc/screen
DEPENDS+=       screen>=4.0:../../misc/screen

[...]

.include "../../category/package/buildlink3.mk"
.include "../../devel/glib2/buildlink3.mk"
.include "../../mk/bsd.pkg.mk"
```

6. 运行 `pkglint` 查看还需要做什么才能使软件包成为“好”的软件包。如果不明白 pkglint 的警告想说什么，可以试试 `pkglint --explain` 或 `pkglint -e`，它们会输出额外解释。
7. 许多情况下软件包尚不能直接构建。最常见情况的说明见下一节[第 14.1 节：常见的软件包类型](14.1.-chang-jian-de-ruan-jian-bao-lei-xing.md)。遵循那里的说明后，希望你能回到这里继续。
8. 运行 `bmake clean` 清除工作目录中已解压的文件。除这些文件外，工作目录中还保存了许多缓存文件和其他系统信息，在你编辑 **Makefile** 之后它们可能已过时。
9. 现在运行 `bmake` 构建软件包。此阶段可能出现的各种问题，请参阅[第 21 章：让软件包正常工作](../di-21-zhang-rang-ruan-jian-bao-zheng-chang-gong-zuo/index.md)。如果解压出的软件包文件需要修复，请多轮运行以下命令：

```sh
$ bmake
$ pkgvi ${WRKSRC}/some/file/that/does/not/compile
$ mkpatches
$ bmake mps
$ bmake clean
```

10. 软件包构建成功后，下一步是安装。运行 `bmake install`，并希望一切正常。
11. 到目前为止，包含软件包所安装文件列表的 **PLIST** 文件几乎是空的。运行 `bmake print-PLIST >PLIST` 生成一个可能正确的列表。用你喜欢的文本编辑器检查该文件，看列表是否合理。
12. 再次运行 `pkglint`，检查生成的 **PLIST** 是否包含无用内容。
13. 运行 `bmake install` 时，软件包已被登记到已安装文件数据库，但文件列表为空。要修正这一点，请运行 `bmake deinstall`，然后再次运行 `bmake install`。现在软件包会按 **PLIST** 中的文件列表登记。
14. 运行 `bmake clean update`，一步重新执行上述所有步骤，确保 PLIST 正确且整个软件包按预期创建。
15. 运行 `pkglint`，看是否还有遗留事项。
16. 把软件包提交到 pkgsrc-wip 或主 pkgsrc；见[第 23 章：提交与入库](../di-23-zhang-ti-jiao-yu-ru-ku/index.md)。
