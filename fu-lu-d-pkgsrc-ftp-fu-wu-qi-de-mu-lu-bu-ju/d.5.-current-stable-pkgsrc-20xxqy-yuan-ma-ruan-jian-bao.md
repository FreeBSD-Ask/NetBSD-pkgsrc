# D.5.current、stable、pkgsrc-20xxQy：源码软件包

这些目录包含“真正的”pkgsrc，即定义如何从源码归档创建二进制软件包的文件。

**current**、**stable** 与 **pkgsrc-20xxQy** 各目录结构相同。每个都包含一个 **pkgsrc** 目录与一个 **pkgsrc.tar.{bz,gz,xz}** 文件。

**pkgsrc** 目录包含 CVS 仓库的快照，会定期更新。**pkgsrc.tar.{bz,gz,xz}** 文件包含与该目录相同的内容，可作为一个整体下载。

**current** 目录包含与 CVS 仓库 HEAD 分支相关的文件。该目录中还有一个额外文件 **pkgsrc-readmes.tar.{bz,gz,xz}**，包含所有 pkgsrc **README**，其中有分类与软件包的信息。

**stable** 目录是指向最新 **pkgsrc-20xxQy** 的符号链接。

**pkgsrc-20xxQy** 目录包含与 CVS 仓库 `-20xxQy` 稳定分支相关的文件。这些目录中有一个额外文件 **pkgsrc-20xxQy.tar.{bz,gz,xz}**，包含 pkgsrc 在分支创建时的状态。
