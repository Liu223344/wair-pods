<!-- release: v0.5.4 -->
<p align="center"><img src="docs/logo.png" width="128" alt="wair-pods logo"></p>

<h1 align="center">wair-pods</h1>

<p align="center">一款免费开源的应用，把 AirPods 的功能带到 Windows 10 和 11 上。</p>

<div align="center">

[![License: GPL-3.0](https://img.shields.io/badge/license-GPL--3.0-blue.svg)](LICENSE)
[![Latest release](https://img.shields.io/github/v/release/Yurcek/wair-pods)](https://github.com/Yurcek/wair-pods/releases/latest)
![Windows 10/11 x64](https://img.shields.io/badge/Windows%2010%2F11-x64-0078D4)
[![Support on Ko-fi](https://img.shields.io/badge/Ko--fi-support-FF5E5B?logo=kofi&logoColor=white)](https://ko-fi.com/yurcek)

</div>

<p align="center"><a href="README.md"><b>English</b></a> | <b>简体中文</b></p>

> [!TIP]
> **无需测试模式，无需改动安全启动。** 大多数 Windows 上的 AirPods 应用都要求你把 Windows 切换到测试模式才能解锁全部功能，这会降低电脑的安全性。wair-pods 不需要：它像普通应用一样安装，安全启动保持开启。据我们所知，wair-pods 是唯一一个能以这种方式提供全部功能的 Windows AirPods 应用。

> [!NOTE]
> wair-pods 是一个独立项目。它不由 Apple Inc. 制作，也与其没有任何隶属、赞助、背书或支持关系。Apple 的产品和功能名称仅用于描述兼容性。

<p align="center">
  <a href="https://github.com/Yurcek/wair-pods/releases/latest"><b>下载</b></a> |
  <a href="#功能特性"><b>功能</b></a> |
  <a href="#安装前须知"><b>安装前须知</b></a> |
  <a href="#安装"><b>安装</b></a> |
  <a href="#卸载"><b>卸载</b></a> |
  <a href="#帮助与反馈"><b>帮助</b></a> |
  <a href="#致谢与支持"><b>致谢</b></a>
</p>

## 目录

- [为什么选择 wair-pods](#为什么选择-wair-pods)
- [功能特性](#功能特性)
  - [连接与电量](#连接与电量)
  - [入耳检测](#入耳检测)
  - [噪声控制](#噪声控制)
  - [按压控制](#按压控制)
  - [听力与健康](#听力与健康)
    - [心率悬浮窗](#心率悬浮窗)
  - [麦克风](#麦克风)
  - [Windows 设置](#windows-设置)
  - [混音器](#混音器)
  - [快捷键](#快捷键)
  - [托盘与附近弹窗](#托盘与附近弹窗)
  - [首次运行](#首次运行)
- [支持的 AirPods](#支持的-airpods)
- [致谢与支持](#致谢与支持)
- [与其他项目的对比](#与其他项目的对比)
  - [wair-pods 与 wpods](#wair-pods-与-wpods)
- [安装前须知](#安装前须知)
  - [系统要求](#系统要求)
  - [已测试的适配器](#已测试的适配器)
  - [安装程序会改什么](#安装程序会改什么)
  - [从使用测试模式的旧版本升级](#从使用测试模式的旧版本升级)
- [安装](#安装)
- [卸载](#卸载)
- [语言](#语言)
- [帮助与反馈](#帮助与反馈)
  - [报告问题](#报告问题)
- [从源码构建](#从源码构建)
- [许可与法律信息](#许可与法律信息)

## 预览

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/home-top-dark.png"><img src="docs/screenshots/home-top-light.png" width="360" alt="wair-pods home screen"></picture></p>

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/popup-desktop-dark.png"><img src="docs/screenshots/popup-desktop-light.png" width="720" alt="wair-pods nearby popup in the corner of a Windows 11 desktop"></picture></p>
<p align="center"><i>Windows 11 桌面角落里的附近弹窗。</i></p>

<details>
<summary>查看完整的主界面</summary>
<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/home-dark.png"><img src="docs/screenshots/home-light.png" width="360" alt="wair-pods full home screen"></picture></p>
</details>

## 为什么选择 wair-pods

- **免费开源。** GPL-3.0，不带自己的驱动。没有试用，没有订阅。
- **开着麦克风也能听立体声。** 你的 AirPods 麦克风在 Windows 里显示为 `Headset (A2DP, <AirPods 名称>)`，例如 "Headset (A2DP, AirPods Pro)"。音乐和游戏音频保持立体声，而不是降到低音质的免提模式。适用于 AirPods 4、AirPods 4（ANC）、AirPods 5、AirPods Pro 2 和 Pro 3 以及 AirPods Max 2；更老的型号只能通过免提模式传麦克风（见[支持的 AirPods](#支持的-airpods)）。
- **给老款 AirPods 的高清语音（实验性）。** 没有立体声麦克风的 AirPods 通过 wair-pods 传麦克风，用 AirPods 和你的蓝牙适配器能支持的最佳语音编解码器，并带麦克风模式和语音增强。应用使用麦克风时声音会变成单声道。可以在 Windows 设置里按设备开启。
- **可以调校的麦克风模式。** 标准、语音突显和宽谱，每种模式都可以选择在你电脑上本地运行的降噪模型。十多个模型，外加"原始"（不做处理）。每个模型都会显示它的算力开销。
- **语音增强。** 让通话里的声音更清晰、更平稳。
- **完整的 AirPods 控制。** 噪声控制（含自适应）、带可调"媒体音量降至"的对对话感知、个性化音量、助听器与媒体辅助、AirPods Pro 3 的心率、按压速度、长按设置、提示音音量等。
- **像 iPhone 一样的附近弹窗。** 当你的 AirPods 在附近并连接着别的设备时，wair-pods 会显示它们和电量。一键连接。支持多副 AirPods。
- **全局生效的快捷键。** 切换噪声控制和麦克风模式、连接或断开、开关混音器、低延迟、助听器等功能，不用离开游戏或通话。
- **混音器。** 把自己的麦克风或任何其他音频设备混进你的 AirPods，各自独立调音量，叠加在其他声音之上。
- **声音和麦克风的低延迟**，适合游戏和通话。两侧各自保持唤醒：游戏声音不迟到，一开口你的声音就到位。
- **小巧、原生、迅速。** 用 Rust 编写，不需要安装 .NET 或 WebView2。一个安装程序装好 wair-pods、它的后台服务和 usbip-win2。安全开启启时也能用。
- **干净熟悉的界面。** 按 iPhone 上 AirPods 设置的风格分组，浅色、深色或自动主题。支持 45 种语言。

## 功能特性

功能只在你的 AirPods 型号支持时才显示。见[支持的 AirPods](#支持的-airpods)。

### 连接与电量

- 在主界面连接、断开和重新连接。连接会把你的 AirPods 从别的设备（比如手机）接过来。
- 每只耳机下方和充电盒下方各有一个电量环，带充电状态，排布和充电盒卡片一样。AirPods Max 显示一个电量值。电量低时你会收到提醒。
- 有多副 AirPods？在主界面顶部切换。
- 三步"配对新 AirPods"向导：打开盒盖、按住背面按钮直到指示灯闪白光、在 Windows"添加设备"里选择它们。

### 入耳检测

- 查看每只 AirPods 的状态：已佩戴、未佩戴或在盒中。
- "入耳检测"在你取下一只 AirPods 时暂停音频（AirPods Max：摘下时暂停）。

### 噪声控制

- 关闭、通透模式、自适应（支持的型号）和降噪。
- 降噪和自适应需要两只 AirPods 都佩戴，除非你开启"单只 AirPod 降噪"。
- "在聆听模式中允许'关闭'"会把"关闭"加进长按耳机柄（AirPods Max：噪声控制按钮）循环切换的模式里。

### 按压控制

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/controls-dark.png"><img src="docs/screenshots/controls-light.png" width="360" alt="wair-pods controls page"></picture></p>

- 双击速度：默认、较慢或最慢。
- 长按时长：默认、较短或最短。
- "长按循环切换"：从关闭、通透模式、自适应和降噪里至少选 2 个。
- 连接提示音等提示音的音量。
- 对话感知的"媒体音量降至"档位，从 10% 到 90%。

### 听力与健康

- **对话感知**在你说话时降低媒体音量并突出人声。
- **个性化音量**根据周围环境调整媒体音量。
- **听力辅助**（AirPods Pro 2 和 Pro 3）：助听器，外加用于音乐、视频和通话的媒体辅助。两者都使用你 iPhone 或 iPad 上的听力设置，所以要先在那里设置好。助听器在通透模式下工作。媒体辅助的通话场景只在通话使用免提模式时有效。
- **心率**（AirPods Pro 3）用 AirPods 的传感器显示你的 BPM。不是医疗器械。

#### 心率悬浮窗

<p align="center"><img src="docs/screenshots/heart-rate.png" width="480" alt="The heart rate overlay showing 72 BPM"></p>

在 AirPods Pro 3 上，你的脉搏可以一直显示在屏幕上，位于游戏和其他应用之上，点击会穿透它。在 wair-pods 的 Windows 设置页 > 心率悬浮窗里开启。

- **样式和颜色：** 心形加 BPM 或仅 BPM，固定颜色或跟随脉搏变色。
- **大小：** 从 50% 到 300%。
- **位置：** 选一个角落，或开启"在屏幕上移动"后拖到任意位置、任意显示器。用完记得关闭，这样点击才会重新穿透它。

### 麦克风

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/mic-modes-dark.png"><img src="docs/screenshots/mic-modes-light.png" width="360" alt="wair-pods mic modes settings"></picture></p>

- 麦克风方位：自动、始终左侧或始终右侧。
- **麦克风模式：** 标准、语音突显和宽谱。在主界面选择。在 wair-pods 的 Windows 设置页 > 麦克风模式里开关模式并为每种模式选择模型。每个模型都会显示它在你电脑上的算力开销和新增延迟。
- **语音增强：** 关闭、受 Apple 启发、清晰人声自动音量或清晰人声全频段音量。对所有设备生效。

> [!NOTE]
> 麦克风模式是 wair-pods 自己的处理，不是 Apple 的。wair-pods 在你的电脑上运行开源降噪模型，并借用 Apple 的模式名称。

<details>
<summary>全部麦克风模式模型</summary>

- **标准：** GTCRN-vd 16k + HB 增益（默认）、GTCRN 16k + HB 直通。
- **语音突显：** DPDFNet-8 48k（默认）、DPDFNet-8 48k 4 线程、DPDFNet-2 48k、NSNet2 48k、FastEnhancer-L/M/S/B/T 48k、DFN3 + 残差滤波。
- **宽谱：** WebRTC HPF + NS very high（默认）、残差滤波（Wiener）、原始（不处理）。

</details>

### Windows 设置

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/windows-settings-dark.png"><img src="docs/screenshots/windows-settings-light.png" width="360" alt="wair-pods Windows settings page"></picture></p>

针对每副耳机（连接时）：

- **停用免提模式**让音频保持立体声，麦克风改由 wair-pods 传入。如果保留免提模式，使用免提麦克风的应用会接管 AirPods 的麦克风，`Headset (A2DP, <AirPods 名称>)` 会静音，直到那个应用停止使用。在没有立体声麦克风的 AirPods 上，免提模式默认保持开启，因为那是它们唯一的麦克风。
- **低音频延迟**让 AirPods 的声音通道保持唤醒，声音立即播放。可能更耗电。
- **低麦克风延迟**让 AirPods 麦克风保持唤醒，应用一打开麦克风你的声音就到位。它在麦克风经由 wair-pods 传入时显示。开启高清语音时，它会保持语音链路，所以声音全程为单声道。可能更耗电。
- **高清语音（实验性）**，给没有立体声麦克风的 AirPods：wair-pods 接管这副耳机的免提，用 AirPods 和你的蓝牙适配器能支持的最佳语音编解码器（至少不低于 Windows 自己的免提音质）把麦克风送到 `Headset (HD, <AirPods 名称>)`，并带麦克风模式和语音增强。应用使用麦克风时声音会变成单声道。默认关闭。

针对应用：

- 麦克风模式：开关模式并为每种模式选模型。
- 混音器和快捷键（见下文）。
- [心率悬浮窗](#心率悬浮窗)：样式、颜色、大小和位置。
- 随 Windows 启动（登录时在托盘中打开）。
- 主题：浅色、深色或自动（自动跟随 Windows）。
- 语言。
- 使用 Windows 主题色。

### 混音器

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/mixer-dark.png"><img src="docs/screenshots/mixer-light.png" width="360" alt="wair-pods mixer page"></picture></p>

- 把 AirPods 的麦克风、另一个麦克风或任何其他输出混进你的 AirPods，叠加在 Windows 音频之上。适合检查自己的声音，或听第二台设备。
- 勾选设备即可加入，并单独设置它的音量。
- "播放勾选的设备"一键全部静音，并保留你的选择供下次使用。

### 快捷键

<details>
<summary>查看完整的快捷键界面</summary>
<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/hotkeys-dark.png"><img src="docs/screenshots/hotkeys-light.png" width="360" alt="wair-pods hotkeys page"></picture></p>
</details>

- 在 wair-pods 的 Windows 设置页 > 快捷键里设置自己的按键。它们在任何应用里都生效，即使 wair-pods 在托盘中也一样。
- **噪声控制：** 下一模式（与长按相同的模式）或每个模式一个键。再按一次某模式的键，就回到之前的模式。
- **麦克风模式：** 下一模式（你开启的模式）或每个模式一个键。
- **打开 / 关闭：** 混音器、低音频延迟、低麦克风延迟、免提模式、对话感知、助听器和媒体辅助。给两者设同一个键，一键切换。
- **连接 / 断开：** 连接上次使用的 AirPods 或断开已连接的。给两者设同一个键，一键切换。
- **显示或隐藏 wair-pods。**
- 开箱即用：**Win+Alt+N** 切换噪声控制，**Win+Alt+V** 切换麦克风模式，**Win+Alt+L** 开关低麦克风延迟。随时可以修改或删除。
- 点击按键即可修改，按 Esc 取消，按 Backspace 或垃圾桶按钮删除。当两个操作撞键、或按键已被其他应用占用时，wair-pods 会提醒你。
- 每次切换都会弹一条小提示。麦克风模式和开关切换还会播放一声短音。不喜欢的话，在快捷键页面关掉提示音。

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/notification-dark.png"><img src="docs/screenshots/notification-light.png" width="300" alt="wair-pods hotkey notification"></picture></p>

### 托盘与附近弹窗

- 左键点击托盘图标打开快速状态卡。点击卡片外部关闭。右键选择设置打开完整窗口。
- 连接后，卡片会停留五秒。拖动滑块调节 Windows 默认输出音量，或选择支持的聆听模式。托盘卡片还有一个绿色的"已连接"按钮用来断开。
- 当你的 AirPods 在附近并连接着别的设备时，会弹出显示图片、名称和电量的弹窗，带"连接"和"暂不"。
- 附近有多副 AirPods？会弹出"连接 AirPods？"列表。按 Esc 关闭。
- 附近检测在你的 AirPods 连接过一次之后生效。

### 首次运行

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/first-run-dark.png?v=0.5.0"><img src="docs/screenshots/first-run-light.png?v=0.5.0" width="360" alt="wair-pods welcome screen"></picture></p>

首次启动时，wair-pods 会显示一段简短的欢迎界面，包含条款和"非 Apple 出品"的说明。法律信息页随时可以在应用里找到。

## 支持的 AirPods

支持 AirPods（第一、二、三代）、AirPods 4 和 4（ANC）、AirPods 5、AirPods Pro（第一代）、Pro 2 和 Pro 3，以及 AirPods Max（第一代）和 Max 2。电量在所有型号上都能用。其他功能取决于型号：

- "单只 AirPod 降噪"适用于 AirPods 4（ANC）、AirPods 5 和所有 AirPods Pro。
- "在聆听模式中允许'关闭'"适用于 AirPods Pro 2 和 AirPods Pro 3。
- 助听器和媒体辅助适用于 AirPods Pro 2 和 AirPods Pro 3。
- AirPods（第一代）和 AirPods（第二代）还支持麦克风方位设置。
- AirPods Max 使用佩戴检测。
- 立体声麦克风（`Headset (A2DP, <AirPods 名称>)`）、麦克风模式和语音增强适用于 AirPods 4、AirPods 4（ANC）、AirPods 5、AirPods Pro 2、Pro 3 和 AirPods Max 2。AirPods（第一、二、三代）、AirPods Pro（第一代）和 AirPods Max（第一代）无法以立体声传麦克风：只能走 Windows 的免提模式，或通过 wair-pods 的高清语音（实验性），且应用使用麦克风时声音会变成单声道。

## 致谢与支持

wair-pods 是 [fpndev (rimjoeh)](https://github.com/FPNDev/wpods) 的 [WPods](https://github.com/FPNDev/wpods) 的修改版，基于 GPL-3.0 发布。它保留了 WPods 的功能及其处理蓝牙和音频的方式，用 Rust 重写并换了原生界面，并加入了 AirPods 充电盒弹窗、自己的 3D 设备动画和自己的品牌标识。WPods 的修复仍在定期移植。

一些修复和功能来自在 WPods 上发起的 PR；每个移植它们的提交都会注明：

- [@nyakojiru](https://github.com/nyakojiru) - 在 AirPods 拒绝后补完音频流重启（[FPNDev/wpods#46](https://github.com/FPNDev/wpods/pull/46)，首个提交）
- [@Ahmed-Samir69](https://github.com/Ahmed-Samir69) - 心率悬浮窗（[FPNDev/wpods#49](https://github.com/FPNDev/wpods/pull/49)）
- [@Leo9481](https://github.com/Leo9481) - 会话关闭后不再留心率线程（[FPNDev/wpods#48](https://github.com/FPNDev/wpods/pull/48)，第 24 项）
- [@inevolin](https://github.com/inevolin) - 关掉 usbip-win2 里会在启动时弄坏适配器的关机任务（[FPNDev/wpods#6](https://github.com/FPNDev/wpods/pull/6)）

如果 wair-pods 对你有用，可以在 Ko-fi 上支持两个项目：原作者 [fpndev](https://ko-fi.com/fpndev)，他的捐款用来买测试用的 AirPods，让两个应用都变得更好（[收据](https://github.com/FPNDev/wpods/discussions/5)）；以及制作 wair-pods 的 [Yurcek](https://ko-fi.com/yurcek)。

设备动画背后的 3D 模型在 [tools/device-renders/README.md](tools/device-renders/README.md) 中署名。

## 与其他项目的对比

Windows 内外还有其他 AirPods 项目。下面是它们的对比。

| 功能                                       | wair-pods     | [wpods](https://github.com/FPNDev/wpods)（FPNDev） | [NTPods](https://github.com/arctumn/ntpods)（arctumn） | [NTPods](https://github.com/Ripthulhu/ntpods)（Ripthulhu fork） | [LibrePods](https://github.com/kavishdevar/librepods) | [MagicPods](https://magicpods.app/) |
| ------------------------------------------ | ------------- | ------------------------------------------------- | ----------------------------------------------------- | -------------------------------------------------------------- | ----------------------------------------------------- | ------------------------------------ |
| 平台                                       | Windows 10/11 | Windows 10/11                                     | Windows 10/11                                         | Windows 11                                                     | Android、Linux                                        | Windows（Linux 经 Steam）            |
| 价格                                       | 免费          | 免费                                              | 免费                                                  | 免费                                                           | 免费                                                  | 付费（试用）                         |
| 开源                                       | 是，GPL-3.0   | 是，GPL-3.0                                       | 是，GPL-3.0                                           | 是，GPL-3.0                                                    | 是，GPL-3.0                                           | 否                                   |
| 需要测试模式                               | **否**        | **否**                                            | 是                                                    | 仅可选驱动需要                                                 | 否（Android 上多数设备需 root）                       | 仅 MagicAAP 驱动需要                 |
| 电量（含充电盒）                           | 是            | 是                                                | 是                                                    | 是                                                             | 是                                                    | 是                                   |
| 入耳检测                                   | 是            | 是                                                | 是                                                    | 部分                                                           | 是                                                    | 是                                   |
| 噪声控制（含自适应）                       | 是            | 是                                                | 是                                                    | 是                                                             | 是                                                    | 是（需 MagicAAP）                    |
| 对话感知                                   | 是            | 是                                                | 是                                                    | 是                                                             | 是                                                    | 是（需 MagicAAP）                    |
| 个性化音量                                 | 是            | 是                                                | 是                                                    | 是                                                             | 是（Android）                                         | 是（需 MagicAAP）                    |
| 助听器                                     | 是\*          | 是\*                                              | 实验性                                                | 实验性                                                         | 部分（Android，需 root）                              | 否                                   |
| 心率                                       | 是（Pro 3）   | 是（Pro 3）                                       | 是（Pro 3）                                           | 是                                                             | 实验性（Android）                                     | 否                                   |
| 长按自定义                                 | 是            | 是                                                | 否                                                    | 是                                                             | 是（Android）                                         | 是（需 MagicAAP）                    |
| 开麦克风时保持立体声                       | 是            | 是                                                | 是                                                    | 是                                                             | 实验性                                                | 否                                   |
| 麦克风降噪模式（可选模型）                 | 是            | 是                                                | 否                                                    | 否                                                             | 否                                                    | 否                                   |
| 语音增强                                   | 是            | 是                                                | 否                                                    | 否                                                             | 否                                                    | 否                                   |
| 低延迟模式                                 | 是            | 是                                                | 否                                                    | 是                                                             | 否                                                    | 是                                   |
| 附近弹窗                                   | 是            | 是                                                | 是                                                    | 是                                                             | 是（Android）                                         | 是                                   |
| 头部手势                                   | 否            | 否                                                | 否                                                    | 否                                                             | 是（Android）                                         | 否                                   |
| 非 Apple 耳机                              | 否            | 否                                                | 部分（Beats）                                         | 部分（Powerbeats Pro 2）                                       | 否                                                    | 是（Beats、Galaxy Buds、索尼等）     |

\* 目前只在 AirPods Pro 2 上测试过。需要先在 iPhone 或 iPad 上设置听力。在其他 AirPods 上试过？请[提交 issue](https://github.com/Yurcek/wair-pods/issues)。

### wair-pods 与 wpods

wair-pods 由 wpods 发展而来，两者几乎共享一切：蓝牙服务、AirPods 功能、麦克风模式和设计。wpods 的修复也在持续移植过来。wair-pods 有几点不同：

- **原生应用**，用 Rust 和 [Rune](https://github.com/anomalyco/rune) 界面工具包编写（见下文）。
- **其他适配器上的受限模式。** 有些蓝牙适配器不是通过 USB 连接的，AirPods 功能无法使用它们。在这类适配器上，wair-pods 仍能显示电量和充电盒弹窗、连接和断开，并运行混音器和低音频延迟。需要 USB 适配器的功能会被隐藏。
- **心率悬浮窗。** 在 AirPods Pro 3 上，你的脉搏可以按你选择的大小和位置一直显示在屏幕上，位于游戏和其他应用之上。
- **3D 动画**，主页和弹窗里展示每种 AirPods 型号。

#### Rust 和 Rune 带来了什么

wpods 是一个 C#（.NET）应用加一个 C++ 辅助程序，界面是 WebView2 里显示的 React 网页。wair-pods 把同样的部件用 Rust 重造：

- **无需安装运行时。** 没有 .NET，也没有 WebView2。安装程序复制 wair-pods、它的服务和 usbip-win2，仅此而已。
- **界面由应用自己绘制。** Rune 通过 wgpu（Direct3D 12）在应用自己的进程里用 GPU 绘制。旁边没有浏览器引擎，也没有 WebView2 进程。
- **从蓝牙数据包到像素只用一种语言。** 服务、AirPods 协议、音频管线和界面全是 Rust。C# 侧和 TypeScript 侧之间不传消息，也不经过 C++ 辅助程序。界面从应用状态的同一份快照重建，所以不会失步。
- **音频路径里没有垃圾回收。** 麦克风流、编解码器胶水层和混音器运行时没有 GC 停顿。编解码器和降噪模型本身（FFmpeg、liblc3、RNNoise、DeepFilterNet、WebRTC）两个应用用的是同一批原生库。
- **线程由编译器把关。** 蓝牙代理、AirPods 会话、附近扫描和音频各自跑在自己的线程上。Rust 拒绝编译在线程间不安全共享数据的代码。
- **无硬件也能测试。** 近 500 个自动化测试回放 AirPods 数据包、蓝牙流量和连接序列。每个页面和弹窗还能从命令行渲染成图片——这里的截图和所有语言的布局就是这样检查的。

#### 实测数据

<p align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/benchmark-dark.png"><img src="docs/screenshots/benchmark-light.png" width="720" alt="wair-pods against wpods: the window opens 56% faster, 29% less memory with the window open, 39% less in the background, 83% less for the Bluetooth service"></picture></p>

- **窗口打开快 56%。** 上屏 0.23 秒而不是 0.53 秒，内容绘制早 40%（0.47 秒而不是 0.77 秒）。
- **开窗时少用 29% 内存。** 应用加服务共 82 MB，对比 115 MB，且是一个进程而不是七个。
- **后台少用 39% 内存。** 在托盘中，应用加服务共 20 MB，对比 33 MB。
- **蓝牙服务少用 83% 内存。** 3 MB 而不是 17 MB。

于 2026-12-15 在一台 Windows 11 电脑（NVIDIA GPU）上测得，对比 wpods v0.4.5，AirPods 已配对但未连接。每项数字是 5 次启动（或托盘中 3 分钟）的中位数。内存为任务管理器显示值，按应用的所有进程求和。

如果你喜欢 wpods 的做法，它也是很棒的应用。两者都免费开源。

基于各项目的 README、网站和源码（截至 2026-10-26；wpods：v0.4.5，2026-11-30）。如有错漏，请[提交 issue](https://github.com/Yurcek/wair-pods/issues)。

## 安装前须知

### 系统要求

- Windows 10（2004 或更高版本）或 Windows 11，x64。
- 安装需要管理员权限。
- 一个通过 USB 连接的蓝牙适配器（内置或外接），才能用全部功能。其他适配器上 wair-pods 以受限模式运行：电量、充电盒弹窗、连接、混音器和低音频延迟。

### 已测试的适配器

- **Intel Wi-Fi 6E AX211**（USB ID 8087:0033）- AirPods Pro 2 和 3 - 由维护者测试
- **Intel Wireless-AC 9460/9560**（USB ID 8087:0AAA）- AirPods Pro 2 - 由 [@KarlTaok](https://github.com/KarlTaok) 测试（[报告](https://github.com/FPNDev/wpods/issues/2)）
- **MediaTek RZ616 (MT7922)**（USB ID 0E8D:0616）- AirPods Pro 3 - 由 [@marcoturi](https://github.com/marcoturi) 测试（[报告](https://github.com/FPNDev/wpods/issues/9)）

感谢所有提供适配器报告的人！

其他 AirPods 型号和其他蓝牙适配器（Realtek、Qualcomm、Broadcom 等）也支持，但尚未测试。有些电脑的蓝牙适配器是组合 USB 设备的一部分，比如上面的 MediaTek RZ616。wair-pods 同样支持这类设备。

**你的适配器报告能帮到所有人。** 每个蓝牙适配器都略有不同，所以请告诉我们 wair-pods 在你的适配器上表现如何——哪怕一切正常：[发送适配器报告](https://github.com/Yurcek/wair-pods/issues/new?template=adapter_report.yml)。只要两分钟，就能让下一个人放心用同一款适配器。

### 安装程序会改什么

- **你的蓝牙适配器：** wair-pods 的后台服务用 WinUSB（Windows 内置）接管它，再作为虚拟适配器交还给 Windows。你的蓝牙设备照常工作。
- **usbip-win2：** 安装程序静默安装这些由 Vadym Hrynchyshyn 编写的微软签名 USB/IP 驱动（BSD 2-Clause）。它们提供虚拟蓝牙适配器和 wair-pods 的麦克风。
- **可逆：** 卸载 wair-pods 时适配器交还给 Windows 自带驱动；如果 10 分钟内接管失败 3 次，也会自动交还。
- 你自担风险进行这些操作。wair-pods 不提供任何担保。

### 从使用测试模式的旧版本升级

旧版 WPods 需要 Windows 测试模式并关闭安全启动。这个版本两者都不需要。安装程序会提供关闭测试模式、并建议重新打开安全启动。请准备好 BitLocker 恢复密钥：这些改动之后 Windows 可能会要求它。

## 安装

1. 从[最新发布页](https://github.com/Yurcek/wair-pods/releases/latest)**下载** `wair-pods-Setup.exe`。
2. **运行它。** 阅读并接受条款。条款会解释蓝牙适配器的接管。
3. **选择选项：**
   - 创建桌面快捷方式（默认关闭）。
   - 登录时启动 wair-pods（默认开启）。
   - 自动保持 wair-pods 为最新版（默认开启）。
4. 安装程序装好 wair-pods、它的后台服务和 usbip-win2。安装程序要求重启就重启。
5. **打开 wair-pods**，在欢迎界面接受条款。在电脑附近打开 AirPods 充电盒（AirPods Max：把它们从智能充电盒中取出），点击**连接**。还没配对？使用"配对新 AirPods"或"打开蓝牙设置"。

如果安装失败，再运行一次安装程序。

**更新：** wair-pods 会自我更新。它检查新版本，在后台下载，并在下次启动时安装。想立即更新，当 wair-pods 显示新版本时点击**立即更新**。可以在 wair-pods 的 Windows 设置页关闭自动更新。手动运行更新的安装程序也可以，并保留你的选择。

## 卸载

1. 打开 Windows **设置 > 应用 > 已安装的应用**，找到 **wair-pods** 并选择**卸载**。
2. 选择是否同时删除你的 wair-pods 设置（默认否）。随后它会把蓝牙适配器交还给 Windows 自带驱动，并删除 wair-pods 和启动项。

## 语言

wair-pods 支持 45 种语言：

阿拉伯语、孟加拉语、保加利亚语、加泰罗尼亚语、中文（简体；繁体，台湾；繁体，香港）、克罗地亚语、捷克语、丹麦语、荷兰语、英语（美、英、澳、印）、芬兰语、法语（法、加）、德语、希腊语、古吉拉特语、希伯来语、印地语、匈牙利语、印尼语、意大利语、日语、卡纳达语、哈萨克语、韩语、立陶宛语、马来语、马拉雅拉姆语、马拉地语、挪威书面语、奥里亚语、波兰语、葡萄牙语（巴西、葡萄牙）、旁遮普语、罗马尼亚语、斯洛伐克语、斯洛文尼亚语、西班牙语（西班牙、拉美、美）、瑞典语、泰米尔语、泰卢固语、泰语、土耳其语、乌克兰语、乌尔都语和越南语。

阿拉伯语、希伯来语和乌尔都语使用从右到左的布局。除英语和乌克兰语外，其他翻译都借助 AI 完成且尚未经母语者审校。发现不对的地方？请[提交 issue](https://github.com/Yurcek/wair-pods/issues)。

在 wair-pods 的 Windows 设置页里选择"与 Windows 相同"或指定语言。切换立即生效。

## 帮助与反馈

发现 bug、有想法，或者 AirPods 用起来不对劲？请[提交 issue](https://github.com/Yurcek/wair-pods/issues/new/choose)。

### 报告问题

Issue 表单会要几项信息。它们能帮我们更快定位原因，尤其是你的蓝牙适配器和 wair-pods 日志。

<details>
<summary>怎么找到我的蓝牙适配器？</summary>

1. 右键开始按钮，选择**设备管理器**。
2. 展开**蓝牙**。你的适配器是名称类似"Intel(R) Wireless Bluetooth(R)"、"Realtek Bluetooth Adapter"或"MediaTek Bluetooth Adapter"的条目（不是你的耳机或其他设备）。
3. 右键它 > **属性** > **详细信息**选项卡 > 选择**硬件 ID**。复制第一行，例如 `USB\VID_8087&PID_0033&REV_0000`。

把名称和这一行放进你的报告。

</details>

<details>
<summary>怎么拿到 wair-pods 日志？</summary>

wair-pods 保留两份日志：

- 后台服务：`C:\ProgramData\wair-pods\logs`
- 应用：`%LOCALAPPDATA%\wair-pods\logs`（把路径粘进文件资源管理器地址栏）

右键每个 `logs` 文件夹 > **压缩为 ZIP 文件**，然后把两个 zip 拖进 issue。如果超过 25 MB，上传到 OneDrive、Google Drive 等网盘并粘贴链接。

日志包含你设备的名称和蓝牙地址。它们绝不包含配对密钥、音频或你输入的任何内容。

</details>

<details>
<summary>我的 Windows 是什么版本？</summary>

按 **Win+R**，输入 `winver` 并回车。复制版本和内部版本号，例如"Version 24H2 (OS Build 26100.2605)"。

</details>

<details>
<summary>我的 wair-pods 是什么版本？</summary>

打开 wair-pods 的 Windows 设置页。版本显示在**更新**下面。

</details>

## 从源码构建

wair-pods 是一个 Rust workspace：`crates/wair-app`（应用，用 [Rune](https://github.com/anomalyco/rune) 界面）、`crates/wair-service`（后台服务）、`crates/wair-core`、`crates/wair-audio`、`crates/wair-win` 和 `crates/wair-ipc`。

- Rust（stable，MSVC 工具链）和 Windows SDK（用于图标和版本资源）。
- `cargo build` 构建两个程序；`cargo test` 跑测试。麦克风用到的原生库（FFmpeg、ONNX Runtime、降噪模型）由 `native\*.ps1` 构建到 `.build\native\bin`。
- `.\build.ps1` 构建全部并用 Inno Setup 6 打包 `dist\wair-pods-Setup.exe`。

## 许可与法律信息

wair-pods 是基于 GPL-3.0 许可的免费软件。见 [LICENSE](LICENSE)。第三方组件及其许可列在 [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt)。
wair-pods 不由 Apple Inc. 制作，也与其没有任何隶属、赞助、背书或支持关系。

Apple、AirPods、AirPods Pro、AirPods Max、iPhone、iPad 和 Mac 是 Apple Inc. 在美国和其他国家注册的商标。功能名称（降噪、通透模式、自适应、对话感知、个性化音量、听力辅助、助听器、媒体辅助、标准、语音突显、宽谱）是 Apple 的名称，仅用于描述兼容性。

wair-pods 按原样提供，不附任何形式的担保。心率不是医疗器械，也不用于医疗用途。
