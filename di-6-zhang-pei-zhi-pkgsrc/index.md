# 第 6 章 配置 pkgsrc

整个 pkgsrc 系统通过一个文件配置，通常名为 **mk.conf**。pkgsrc 在哪个目录查找该文件取决于安装方式。在 NetBSD 上，当使用基本系统中的 [make(1)](https://man.netbsd.org/make.1) 时，该文件位于 **/etc/** 目录。其他所有情况下，默认位置是 `${PREFIX}/etc/`，具体取决于你让 bootstrap 程序把二进制软件包安装到哪里。

该配置文件的格式与常见的 BSD 风格 **Makefile** 相同。整个 pkgsrc 的配置都靠在该文件中设置变量来完成。注意，你可以定义各种变量，并且不会有特殊的错误检查（例如拼写错误检查）。
