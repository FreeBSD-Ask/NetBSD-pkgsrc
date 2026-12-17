# 第 15 章 编写 Makefile

pkgsrc 由许多 **Makefile** 片段组成，每个片段构成 pkgsrc 系统的一个定义良好的部分。把 [make(1)](https://man.netbsd.org/make.1) 系统当作编程语言，用它来构建 pkgsrc 这样的大型系统，需要一些纪律才能使代码保持正确且易懂。

**Makefile** 编程的基本要素是变量与 shell 命令。其中甚至可能有更复杂的命令，例如 [awk(1)](https://man.netbsd.org/awk.1) 程序。为确保每条 shell 命令按预期运行，必须在使用变量时正确引用所有变量。

本章介绍 **Makefile** 中相当常见的一些模式，以及随之而来的陷阱。
