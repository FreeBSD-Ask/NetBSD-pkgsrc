# A.1.files

## A.1.1.Makefile

```sh
# $NetBSD$
#

DISTNAME=       bison-1.25
CATEGORIES=     devel
MASTER_SITES=   ${MASTER_SITE_GNU:=bison/}

MAINTAINER=     pkgsrc-users@NetBSD.org
HOMEPAGE=       https://www.gnu.org/software/bison/bison.html
COMMENT=        GNU yacc clone

GNU_CONFIGURE=  yes
INFO_FILES=     yes

.include "../../mk/bsd.pkg.mk"
```

## A.1.2.DESCR

```sh
GNU version of yacc.  Can make re-entrant parsers, and numerous other
improvements.  Why you would want this when Berkeley yacc(1) is part
of the NetBSD source tree is beyond me.
```

## A.1.3.PLIST

```sh
@comment $NetBSD$
bin/bison
man/man1/bison.1.gz
share/bison.simple
share/bison.hairy
```

## A.1.4.用 pkglint 检查软件包

NetBSD 软件包系统自带 **pkgtools/pkglint**，可帮助检查这些文件的内容。安装后使用相当简单：切换到要检查的软件包目录并运行 `pkglint`：

```sh
$ pkglint
ERROR: Makefile: Each package must define its LICENSE.
WARN: Makefile:9: HOMEPAGE should migrate from http to https.
NOTE: PLIST:3: The .gz extension is unnecessary for manual pages.
WARN: PLIST:5: "share/bison.hairy" should be sorted before "share/bison.simple".
1 error, 2 warnings and 1 note found.
(Run "pkglint -e" to show explanations.)
(Run "pkglint -fs" to show what can be fixed automatically.)
(Run "pkglint -F" to automatically fix some issues.)
```

根据提供的命令行参数（见 [pkglint(1)](https://man.netbsd.org/pkglint.1)），会执行更多检查。例如使用 `pkglint -Wall` 进行非常彻底的检查。
