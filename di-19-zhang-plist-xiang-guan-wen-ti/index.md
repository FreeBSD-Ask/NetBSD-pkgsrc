# 第 19 章 PLIST 相关问题

**PLIST** 文件包含软件包的“打包清单”，即属于该软件包的文件列表（相对于安装时的 `${PREFIX}` 目录），外加一些附加语句——完整列表见 [pkg_create(1)](https://man.netbsd.org/pkg_create.1) 手册页。本章讨论处理 **PLIST** 文件（或多个文件，见下文！）时需要注意的一些问题。
