<div align="center">

<img src="assets/icon.svg" width="96" height="96" alt="goz-win7 图标：绿色星号">

# goz-win7

**Windows 7 SP1 x64 的 [goz-gui](https://github.com/mustafaahci/goz-gui) 分支，由 [goz-win7 引擎](https://github.com/realxumai/goz-win7-engine)驱动，该引擎是 [goz](https://github.com/mustafaahci/goz) 的分支。**

[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
[![Platform: Windows 7 SP1 x64](https://img.shields.io/badge/platform-Windows%207%20SP1%20x64-0078D6.svg)](#系统要求)
[![Rust](https://img.shields.io/badge/rust-1.94%2B-orange.svg)](Cargo.toml)
[![Release](https://img.shields.io/github/v/release/realxumai/goz-win7?label=release)](https://github.com/realxumai/goz-win7/releases/latest)

[English](README.md) | **简体中文**

</div>

goz-win7 是 **goz-gui** 及其 **goz** 引擎的非官方、便携式 Windows 7 SP1 x64 分支。它与上游作者没有关联，也未获其背书；原始 MIT 版权、许可证与署名均保留（见 [NOTICE](NOTICE) 和 [LICENSE](LICENSE)）。三个程序已改名：`goz-win7-gui.exe`（本桌面程序）、`goz-win7.exe`（`es.exe` 风格的命令行）和 `goz-win7d.exe`（索引服务）。服务名为 `goz-win7`，链接使用 `goz-win7:` 协议。

输入几个字母，所有匹配的文件和文件夹就会随输入立即出现；窗口的外观、操作方式和设置保存方式都类似 voidtools Everything 1.5。

从 [Releases](https://github.com/realxumai/goz-win7/releases/latest) 下载便携版 zip。

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/images/hero-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="docs/images/hero-light.png">
  <img src="docs/images/hero-light.png" alt="goz-win7-gui 搜索 c:\demo\ summer：33 张照片、文档、音乐文件和文件夹，匹配项加粗，选中的照片显示在预览窗格">
</picture>

## 特性

- **即时。** goz-win7d 直接在内存索引中回答你输入的内容。结果进入虚拟列表，每次只取 1,024 行，因此一百万个匹配项的滚动流畅度和内存占用都与十个匹配项相当。
- **原生、轻量。** 纯 Win32 与通用控件，使用 Rust 编写：没有 UI 框架、没有 WebView、无需安装运行时。单个 exe 约 5 MB，空闲时私有内存约 6 MB。
- **Everything 1.5 的搜索语法。** 通配符、路径词、`ext:`、`size:`、`dm:`；配合 goz-win7d v0.7.0 还支持 OR（`a|b`）、NOT（`!draft`）、分组、修饰符和宏。`content:` 在文件内容中搜索，由 goz-win7-gui 在你的账户下读取。
- **Everything 式的窗口。** 标签页与多窗口、文件夹/筛选器/书签侧栏、预览窗格（图片、文本和 Windows 预览处理器）、缩略图视图、资源管理器右键菜单、可撤销的高级重命名，以及带编辑器的 Everything 文件列表（`.efu`）。
- **实时。** 新增、修改和删除的文件无需重新搜索即可出现，滚动位置和选择保持不变。goz-win7d v0.7.0 会主动通知变化；使用旧版 goz-win7d 时每 2 秒刷新一次。
- **键盘优先。** 支持 Everything 的快捷键，且每个都可在“选项 → 键盘”中重新绑定；另有全局热键、托盘图标、任务栏跳转列表和 `goz-win7:` 链接。
- **为 Windows 7 而生。** 使用经典 shell 主题，按系统 DPI 缩放，可自定义各部分的字体和颜色，并向屏幕阅读器说明自绘控件。需要更新 API 的 Windows 10/11 特性（每显示器 v2 DPI、深色模式）记录在 [docs/WIN7.md](docs/WIN7.md)。
- **读取 Everything 的文件。** 设置使用 Everything 1.5 的 INI 键；其 `Bookmarks.csv`、`Filters.csv`、`Search History.csv`、`Run History.csv` 和 `Session.json` 可以导入或直接复制过来。

## 截图

<table>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/images/thumbnails.png"><img src="docs/images/thumbnails.png" alt="大缩略图视图，以网格显示 90 张照片，深色主题"></a>
      <br><sub>大缩略图：<code>c:\demo\photos\ ext:jpg</code>，以 90 张照片的网格显示。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/images/syntax.png"><img src="docs/images/syntax.png" alt="使用 OR、NOT、ext: 和 dm: 的搜索，18 条结果，浅色主题"></a>
      <br><sub>Everything 1.5 语法：<code>report|invoice !draft ext:pdf;xlsx dm:thisyear</code>，含 OR、NOT、<code>ext:</code> 与 <code>dm:</code>。</sub>
    </td>
  </tr>
  <tr>
    <td width="50%" valign="top">
      <a href="docs/images/sidebars.png"><img src="docs/images/sidebars.png" alt="结果旁的筛选器和书签侧栏，以及 Rust 源文件的文本预览，浅色主题"></a>
      <br><sub>筛选器与书签侧栏，以及源文件的文本预览。</sub>
    </td>
    <td width="50%" valign="top">
      <a href="docs/images/options.png"><img src="docs/images/options.png" alt="选项对话框的索引页，深色主题"></a>
      <br><sub>选项 → 索引：goz-win7d 的索引选项，从 goz-win7d 读取并应用回 goz-win7d。</sub>
    </td>
  </tr>
</table>

## 系统要求

- **Windows 7 SP1，64 位**，并安装 KB2670838（平台更新）。准确要求、安装、服务命令和已知差异见 [docs/WIN7.md](docs/WIN7.md)。
- **goz-win7d**，随包提供的搜索服务，已安装并运行。便携版 zip 含三个程序；在提升权限的终端运行 `goz-win7d.exe install`，或在 GUI 中选择 **工具 → 安装 goz-win7 服务** 并确认 UAC 提示。它会注册自动启动的 Windows 服务并启动它。

随包引擎为 goz v0.7.0：变化通知、文件夹大小、按创建时间/访问时间/属性/最近修改时间排序、选项 → 索引，以及 Everything 1.5 的 OR、NOT 和分组。goz-win7-gui 会询问 goz-win7d 支持哪些能力，因此旧版 daemon 仍可完成其余功能。

## 安装

从本仓库的 Releases 页面下载便携版 zip（`goz-win7-vX.Y.Z-win7-x64.zip`），然后：

1. 解压到任意位置。zip 内含 `goz-win7-gui.exe`、`goz-win7.exe`、`goz-win7d.exe`、`LICENSE`、`NOTICE`、`THIRD_PARTY_LICENSES.txt`、`README.md` 和 `WIN7.md`。
2. 运行 `goz-win7-gui.exe`。没有服务时它会显示 *“goz-win7 服务未安装”*。
3. 安装服务：在 GUI 中选择 **工具 → 安装 goz-win7 服务**（Windows 会请求提权），或在提升权限的命令提示符中运行 `goz-win7d.exe install`。该操作是幂等的；升级时会刷新服务路径。`goz-win7d.exe status` 显示 `Running` / `Stopped` / `NotInstalled`。

设置保存在 `%APPDATA%\goz-win7-gui`；若想放在 exe 旁边，可在同目录放置包含 `app_data=0` 的 `goz-win7-gui.ini`。`SHA256SUMS.txt` 列出压缩包校验和；可在 PowerShell 中用 `Get-FileHash <文件>` 对比。

> [!NOTE]
> 二进制尚未代码签名，Windows 可能提示“Windows 已保护你的电脑”。选择 **更多信息 → 仍要运行**。对于 zip，也可以先右键 → 属性 → **解除锁定** 再解压。

本项目**不提供 MSI**，也不会出现在“程序和功能”中：交付形式就是便携版 zip 加 `goz-win7d.exe install/uninstall`（ADR-5）。升级前请关闭 goz-win7。`goz-win7d.exe uninstall` 会停止并删除服务；`%APPDATA%\goz-win7-gui` 中的设置以及每用户集成项（开机启动、资源管理器动词、`goz-win7:` 链接、`.efu` 关联、快捷方式）会保留，直到你在“选项 → 常规”中关闭它们。

## 快速上手

启动 goz-win7-gui 后直接输入：结果会跟随每次按键更新。所有词都必须出现在名称中，顺序和大小写不限。先记住几个按键（完整列表见 [键盘快捷键](docs/KEYBOARD.md)）：

| 按键 | 操作 |
| --- | --- |
| 上 / 下 | 在结果中移动，焦点不离开搜索框 |
| Enter | 打开选中结果（在搜索框中，第一次 Enter 会选中你最常打开的结果） |
| Ctrl+Enter | 打开所在文件夹并选中该项 |
| Ctrl+Shift+C | 复制完整路径 |
| F2 | 就地重命名（选中多行时为高级重命名） |
| Ctrl+T / Ctrl+W | 新建标签页 / 关闭标签页 |
| Alt+P | 显示或隐藏预览窗格 |
| Ctrl+Shift+2 / Ctrl+Shift+6 | 大缩略图 / 返回详细信息 |
| Ctrl+D | 收藏当前搜索 |
| Ctrl+P | 选项 |

可以试试这些搜索：

| 搜索 | 查找内容 |
| --- | --- |
| `report ext:pdf;docx` | 名称含 “report” 的 PDF 和 Word 文件 |
| `C:\Projects\ *.rs` | `C:\Projects` 下任意位置的 Rust 源文件 |
| `size:>100mb dm:thisyear` | 今年修改、大于 100 MB 的文件 |
| `invoice\|receipt !draft` | 发票或收据，但排除草稿（需 goz-win7d v0.7.0 或更新） |
| `*.txt content:"to do"` | 内容包含 “to do” 的文本文件（由 goz-win7-gui 读取，而非 goz-win7d） |

“帮助 → 搜索语法”列出搜索框支持的全部内容；goz-win7 的 README 有[完整语法](https://github.com/realxumai/goz-win7-engine#search-syntax)。

## 工作原理

goz-win7-gui 使用 goz-win7 自己的协议 crate，通过命名管道与 goz-win7d 通信，并先确认该管道属于提权运行的 goz-win7 服务。它只向 goz-win7d 请求其 greeting 中列出的能力，因此同一个 goz-win7-gui 可兼容 goz-win7d v0.6.0 和 v0.7.0。goz-win7d 只索引文件名、大小和日期，从不索引内容：`content:` 搜索由 goz-win7-gui 在你的账户下自行读取。更多见[功能参考](docs/FEATURES.md#how-it-works)。

## 文档

- [功能参考](docs/FEATURES.md)：逐个介绍每个菜单、窗格、对话框、选项和设置文件。
- [键盘快捷键](docs/KEYBOARD.md)：全部默认按键。
- [构建](docs/BUILDING.md)：从源码构建与便携版发布。
- [测试](docs/TESTING.md)：各项检查，以及让被测构建远离你的文件和设置的测试钩子。
- [更新日志](CHANGELOG.md)

## 从源码构建

需要 `rust-toolchain.toml` 中固定的工具链（带 `rust-src` 的 nightly）和 MSVC 链接器。克隆本仓库，并把引擎检出到同级的 `../goz`（两者都在 `win7` 分支），然后：

```
cargo build --release --target x86_64-win7-windows-msvc -Z build-std=std,panic_abort
```

这会生成 `target\x86_64-win7-windows-msvc\release\goz-win7-gui.exe`，并静态链接 C 运行时。完整的 Win7 构建、import 门禁和便携版 zip 命令见 [docs/WIN7.md](docs/WIN7.md) 与 [docs/BUILDING.md](docs/BUILDING.md)。

## 贡献

欢迎提交 Issue 和 Pull Request。提交 PR 前请运行 CI 执行的检查：

```
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

手动试用改动时，请把 `GOZ_GUI_DATA_DIR` 和 `GOZ_GUI_REG_ROOT` 指向测试位置，避免被测构建改动你自己的设置和注册表；[docs/TESTING.md](docs/TESTING.md) 列出了所有测试钩子。

## 许可证

原始作品 Copyright (c) 2026 Mustafa Ahci，按 [MIT License](LICENSE) 授权；该版权与许可证原文保持不变。修改部分 Copyright (c) 2026 goz-win7 contributors，同样以 MIT 条款发布。分支署名见 [NOTICE](NOTICE)，静态链接的 Rust crate 许可见 [THIRD_PARTY_LICENSES.txt](THIRD_PARTY_LICENSES.txt)。

goz-win7 是独立、非官方分支：与上游作者及 voidtools 没有关联，也未获其背书。Everything 是 voidtools 的产品。