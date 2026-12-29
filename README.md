# 岚栖阅读 · Lanqi Reader

面向 Windows 的本地阅读器。拖入一本书即可开始，也可以扫描自己的书籍目录，在书架中整理和续读。阅读无需账号或联网。

**[下载 Windows x64 绿色版](https://github.com/harveyxiacn/LanqiReader/releases/download/v1.0.0/LanqiReader-1.0.0-windows-x64.zip)** · [发行说明与 SHA-256](https://github.com/harveyxiacn/LanqiReader/releases/tag/v1.0.0) · [版本记录](https://github.com/harveyxiacn/LanqiReader/blob/main/CHANGELOG.md)

## 绿色版快速开始

1. 将 ZIP 完整解压到有写入权限的文件夹，保留 `portable.flag`，双击 `LanqiReader.exe`。请勿直接从压缩包内运行。
2. 按 **Ctrl + O** 打开文件，或在书房中选择「扫描文件夹」。扫描包含子目录，书架仅记录路径，不会复制原书。
3. 使用滚轮浏览页内内容，按左右方向键翻页。点击流式正文中的句子，在笔记面板写下想法，按「保存」即可保留高亮。点击笔记可返回该页。
4. 迁移时可将书籍放在程序目录下的 `Books` 文件夹，再将整个目录一起复制。绿色版启动时会调整原目录下的书籍路径。目录外的书籍仍使用原路径。

建议使用 Windows 10 / 11 x64 并保留系统 PDF 组件和微软雅黑字体。发布文件未使用代码签名证书。绿色版无需运行安装脚本。需要开始菜单入口时，可选择运行包内的 `Install-CurrentUser.ps1`，它会复制程序到当前用户的本地程序目录并创建快捷方式，使用独立的非便携数据目录。

## 阅读与书房

- 书房支持封面墙、列表、书名筛选、收藏和最近续读。每组展示 12 本书。「移出」保留磁盘文件和笔记，「清空最近」保留书架进度。
- 顶部标签可切换书籍。书籍按需重新打开，进度记到 PDF 页或流式正文分节，不记录页内滚动距离。
- 「目录」展示 PDF 大纲及分页缩略图，或流式正文的分节预览。图像页可切换整页显示。夜间模式保留原图颜色。
- 「笔记」面板提供书内搜索、书签、摘录、页笔记和 Markdown 导出。流式正文支持句子高亮，同页相同句子同时显示高亮。PDF 支持页笔记和可提取文字的检索，暂不支持区域批注和 OCR。
- 流式阅读可切换原文、中文和疏朗排版。点击 A− / A＋ 调节字号或图像显示宽度。

| 快捷键 | 操作 |
| --- | --- |
| Ctrl + O | 打开本地书籍 |
| ← / → 或 Page Up / Page Down | 前后翻页 |
| Ctrl + Tab / Ctrl + W | 下一标签 / 关闭当前标签 |
| Ctrl + F / Ctrl + D | 切换搜索与笔记面板 / 添加书签 |
| F11 | 切换沉浸阅读，隐藏工具栏 |
| Esc | 退出沉浸、收起侧栏或返回书房 |

## 文件支持范围

| 格式 | 1.0 支持 |
| --- | --- |
| PDF | Windows 系统引擎按页渲染，支持部分内嵌目录及文本层。密码保护文件不提供解锁界面。 |
| EPUB | 按书脊顺序读取 XHTML，显示段落、章节标题和常见本地位图。插图独立成页，不完整复现 CSS、复杂表格、SVG 和固定布局。 |
| MOBI / AZW3 | 自研记录解析及 PalmDOC 解压，读取无压缩或 PalmDOC 压缩的 UTF-8 / Windows-1252 正文与基础 KF8 主数据流。复杂 KF8 片段、内嵌图像、HUFF/CDIC 及 DRM 文件不在支持范围内。 |
| TXT | BOM、UTF-8 和 GB18030 回退，常规文件识别中文章节。超过 8 MiB 的 UTF-8 文件使用字节索引，按需读取，采用固定大小分节。 |

书内搜索按页匹配，跨页词组可能无法命中。图文密集的 EPUB、PDF 和超大书库可能需要较多内存或加载时间。请使用可信来源的文件。

## 备份和同步

便携数据位于程序旁的 `Data/reading.json`，上一次有效保存保留为 `reading.bak`。非便携版使用 `%LOCALAPPDATA%\LanqiReader`。避免同时运行多个实例写入同一份数据。

「导出数据」保存 JSON 快照，包含书籍路径、进度、收藏、笔记及偏好。「导入数据」合并书架和笔记，保留本机外观设置。「同步文件夹」手动读写所选目录中的 `lanqi-sync.json`，可搭配已在电脑上同步的文件夹使用。两个设备应依次同步，且保持系统时间准确。

同步按路径关联书籍，使用较新的书架记录，笔记按内容合并去重。删除不会传播，旧笔记可能在合并后重新出现。书籍文件本身不参与同步。数据为明文，仅向可信位置导出，并在迁移或合并前备份。

## 开发

准备 Windows x64、Rust stable MSVC、Visual Studio C++ 构建工具和 Windows SDK。Python 3 用于打包及重新生成测试样书。

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --release --locked
cargo run --locked -- tests/fixtures/sample.epub
cargo build --release --locked
python scripts/package.py
```

默认使用 Iced 软件渲染。可用 `cargo build --release --locked --features gpu` 编译支持 wgpu 的版本。测试包含调用 Windows PDF API 的渲染与像素检查。项目自制样书由 `tests/generate.py` 生成。图标源文件在 `assets`，重新生成图标需 Python Pillow。

## 开源许可

项目源码采用 [MPL-2.0](https://github.com/harveyxiacn/LanqiReader/blob/main/LICENSE)。发行包内附第三方依赖清单和许可说明。
