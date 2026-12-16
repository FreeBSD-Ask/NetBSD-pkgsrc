# B.3.审计系统

安全的假象比完全没有安全更糟。本节列出若干方法，用于确保所请求的安全特性确实有效。

这些说明是在一个源自 NetBSD 7（amd64）的系统上获取并测试的。你的结果可能不同。

## B.3.1.检查 PIE

构建为 PIE 的二进制文件所使用的 ELF 可执行文件类型会改变；未使用 PIE 时：

```sh
$ file /path/to/bin/ary
/path/to/bin/ary: ELF 64-bit LSB executable, x86-64, version 1 (SYSV), dynamically linked (uses shared libs), for NetBSD 7.0, not stripped
```

而下面构建为 PIE 的二进制文件则不同：

```sh
$ file /path/to/pie/bin/ary
/path/to/pie/bin/ary: ELF 64-bit LSB shared object, x86-64, version 1 (SYSV), dynamically linked (uses shared libs), for NetBSD 7.0, not stripped
```

后一种结果才是预期结果。

## B.3.2.检查 partial RELRO

以下命令应列出一个名为 RELRO 的节：

```sh
$ objdump -p /path/to/bin/ary

/path/to/bin/ary:     file format elf64-x86-64

Program Header:
[...]
   RELRO off    0x0000000000000d78 vaddr 0x0000000000600d78 paddr 0x0000000000600d78 align 2**0
```

如果设置了 `PKG_DEVELOPER` 且启用了 RELRO，现在会自动执行此检查。

## B.3.3.检查 full RELRO

动态加载器在检测到 `BIND_NOW` 标志存在时会立即应用 RELRO：

```sh
$ objdump -x /path/to/bin/ary

/path/to/bin/ary:     file format elf64-x86-64

Dynamic Section:
[...]
  BIND_NOW             0x0000000000000000
```

要完全有效，这必须与 partial RELRO（见上文）结合使用。

如果设置了 `PKG_DEVELOPER`，现在会（在支持的地方）自动执行此检查。

## B.3.4.检查 SSP

> **注意**
>
> 用此方法检查 SSP 只在操作系统使用 `libssp` 时有效。近期的 NetBSD/FreeBSD/Linux 版本不使用 `libssp`。

使用 SSP 构建目标文件、二进制文件和库，会影响生成文件中额外符号的存在：

```sh
$ nm /path/to/bin/ary
[...]
                 U __stack_chk_fail
0000000000600ea0 B __stack_chk_guard
```

这可以说明该程序确实是在支持 SSP 的情况下构建的。

如果设置了 `PKG_DEVELOPER` 且启用了 SSP，现在会（在支持的地方）自动执行此检查。
