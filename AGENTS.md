# AGENTS.md

## 构建与环境（Windows）

项目是 Rust workspace（`crates/wair-*`，UI 用 Rune），环境为 Rust stable MSVC（本机 `rustc 1.99.1`）。

- 首次或 `Cargo.lock` 变更后拉依赖：`cargo fetch --locked`。Rune 等 git 依赖需走代理 `http://127.0.0.1:7897`（`HTTPS_PROXY`）。
- 只编译不打包：`cargo build --locked --workspace`，约 8 分钟；产物在 `target\debug\`：`wair-pods.exe`（应用）、`wair-service.exe`（后台服务）。
- 测试：`cargo test --locked --workspace`。
- 完整出安装包：`.\build.ps1`。会先构建 FFmpeg、RNNoise、DeepFilter、WebRTC APM 等原生 DLL 与麦克风模型（需联网下载模型），最后用 Inno Setup 6 打包为 `dist\super-airpods.exe`；加 `-SkipNative` 可复用 `.build\native\bin`。`build.ps1` 的 `$Version` 必须与 `Cargo.toml` 的 `[workspace.package] version` 一致。
- 运行：直接执行 `target\debug\wair-pods.exe`。
- 首次编译可能偶发 `rustc` 崩溃（`STATUS_STACK_BUFFER_OVERRUN`，如编译 `windows` crate 时），重跑即可。

## 约定

- 空间音频直接复用高星开源项目 OpenAL Soft 的 HRTF 渲染，头部姿态参考 LibrePods。只写设备、坐标和音频流适配，禁止自写空间音频算法或替代滤波器。更换实现时注明上游项目、版本和许可证。
- 调试空间音频先运行 `.\native\build-openal.ps1`，把官方 DLL 和适配层放入 `.build\native\bin`。
- 源码与文档改动保持最小、聚焦；不要改版本号或原生脚本，除非任务需要。
- 提交前 `git status` 确认只包含本任务改动，验证通过后做本地英文 commit。
