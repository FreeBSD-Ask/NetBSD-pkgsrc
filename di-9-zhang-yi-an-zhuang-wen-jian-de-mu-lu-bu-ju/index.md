# 第 9 章 已安装文件的目录布局

pkgsrc 安装的文件组织方式与基本系统 **/usr** 目录中的类似，但有些细节不同。这是因为 pkgsrc 最初源自 FreeBSD，并沿用了其文件系统层次结构，后来又受到 NetBSD 的很大影响。不过，无论你在哪个操作系统上使用 pkgsrc，都可以期待相同的 pkgsrc 布局。

pkgsrc 主要有四个根目录，都可以在 **bootstrap/bootstrap** 脚本中配置。以 root 身份安装 pkgsrc 时，默认位置为：

```sh
LOCALBASE=              /usr/pkg
PKG_SYSCONFBASE=        /usr/pkg/etc
VARBASE=                /var
PKG_DBDIR=              /usr/pkg/pkgdb
```

在非特权模式下（以其他用户身份安装 pkgsrc 时），默认位置为：

```sh
LOCALBASE=              ${HOME}/pkg
PKG_SYSCONFBASE=        ${HOME}/pkg/etc
VARBASE=                ${HOME}/pkg/var
PKG_DBDIR=              ${HOME}/pkg/pkgdb
```

这四个目录的用途与结构如下。

- `LOCALBASE` 对应基本系统中的 **/usr** 目录。它是安装文件的“主”目录，包含众所周知的子目录，如 **bin**、**include**、**lib**、**share** 与 **sbin**。
- `VARBASE` 对应基本系统中的 **/var**。某些程序（尤其是游戏、网络守护进程）在正常运行期间需要对其有写权限。
- `PKG_SYSCONFDIR` 对应基本系统中的 **/etc**。它包含软件包的配置文件，以及 pkgsrc 自身的 **mk.conf**。
