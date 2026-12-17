# 第 18 章 Buildlink 方法

Buildlink 是 pkgsrc 中的一个框架，控制软件包的 configure 与 build 过程能看到哪些头文件和库。它分两步实现：

1. 把依赖项的头文件和库符号链接到 `BUILDLINK_DIR`，该目录默认是 `WRKDIR` 的子目录。
2. 创建 wrapper 脚本代替常规编译工具，把 `-I${LOCALBASE}/include` 与 `-L${LOCALBASE}/lib` 转换为对 `BUILDLINK_DIR` 的引用。wrapper 脚本还会让某些操作系统上的原生编译器看起来像 GCC，从而使那些预期使用 GCC 的软件包无需修改就能用这些原生编译器构建。

这会规范化软件包的构建环境，让软件包不受已安装的其他软件影响，一致地构建。请注意，常规系统头文件与库路径（例如 **/usr/include**、**/usr/lib** 等）始终会被搜索——buildlink3 的设计目的是让软件包构建与系统自带之外的软件隔离。
