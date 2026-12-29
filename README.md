# 岚栖阅读 · Lanqi Reader

一款用 Rust 编写的 Windows 桌面阅读器。把书拖进窗口即可阅读，无需注册或导入书库。

## 开始阅读

按 **Ctrl + O** 选择本地文件，也可以将文件拖到窗口，或将文件路径作为启动参数传入。用鼠标滚轮浏览当前页，用 **← / →** 或 **Page Up / Page Down** 翻页。底部滑块可跳转，按 **Esc** 返回首页。

工具栏里的 **A− / A＋** 调整正文字号或 PDF 显示宽度。夜间模式会改变界面和流式正文的配色，PDF 保留原色。

## 0.1.0 预览版

| 格式 | 当前支持范围 |
| --- | --- |
| PDF | 通过 Windows PDF 引擎按页渲染，保留原始版式。暂不支持选字、批注和密码输入。 |
| EPUB | 按书脊顺序读取 XHTML 正文，保留基本段落。暂不显示内嵌图片和原书样式。 |
| MOBI | 支持未加密、无压缩或 PalmDOC 压缩的传统 MOBI 正文，支持 UTF-8 和 Windows-1252。暂不支持 HUFF/CDIC 和 KF8 专有排版。 |
| TXT | 优先识别 BOM 和 UTF-8，其他内容尝试用 GB18030 解码。 |

流式正文按内容分节，每节作为一页滚动阅读。进度记到当前节或 PDF 页，暂不记录页内滚动距离。文本类书籍会整体载入内存，大文件可能需要较长时间。请优先使用来自可信来源的书籍。

## 本地数据

阅读无需联网。最近 8 本书的文件路径、页码、缩放和主题保存在 `%LOCALAPPDATA%\LanqiReader\reading.json`。首页的「清空记录」会移除最近阅读列表及其页码，不会删除书籍。程序不会修改原书。

## 从源码运行

在 Windows 10 / 11 x64 上准备 Rust stable MSVC 工具链、Visual Studio C++ 构建工具和 Windows SDK，在项目根目录运行以下命令。

```powershell
cargo run --locked -- tests/fixtures/sample.epub
cargo build --release --locked
```

生成的程序位于 `target\release\lanqi-reader.exe`。当前版本依赖 Windows 系统 PDF 组件。

## 开发与测试

```powershell
cargo fmt --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked
```

仓库内的微型样书可通过 `python tests/generate.py` 重新生成。PDF 测试会调用 Windows 系统组件并检查输出像素，需要允许系统组件读取样书。

界面与阅读状态在 `src/main.rs`，正文提取与分节在 `src/book.rs`，二进制记录解析和 PDF 渲染分别在 `src/mobi.rs` 和 `src/pdf.rs`。

## 许可证

项目源码采用 [Mozilla Public License 2.0](LICENSE)。第三方依赖遵循各自的许可证。
