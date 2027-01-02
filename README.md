<div align="center">

<img src="docs/logo.png" alt="" width="82">

# super-airpods

简体中文 · [English](README.en.md)

**在 Windows 上开盒看电量，点一下托盘就能调音量、切换降噪。**

[下载安装包](https://github.com/Liu223344/super-airpods/releases/download/0.6.0/super-airpods.exe) · [版本说明与校验值](https://github.com/Liu223344/super-airpods/releases/latest) · [反馈问题](https://github.com/Liu223344/super-airpods/issues/new)

Windows 10 2004 及以上版本 / Windows 11 · x64 · GPL-3.0

</div>

> [!IMPORTANT]
> **安装前请确认你有备用输入设备。** 完整功能会更改兼容蓝牙适配器的驱动配置。部分用户反馈安装后蓝牙鼠标等外设无法连接。若日常只用蓝牙键鼠，建议先接上有线设备或准备好触控板。出现异常时请看[卸载与恢复](#卸载与恢复)。

[心率记录与悬浮窗](#心率记录与悬浮窗) · [电量与声音传输](#电量与声音传输) · [首次安装](#首次安装) · [常见问题](#兼容性与常见问题)

## 从开盒到听歌

<p align="center">
  <img src="docs/zh/nearby.png" width="31%" alt="手动连接时，开盒即可查看左右耳和充电盒电量，并点击连接">
  <img src="docs/zh/connecting.png" width="31%" alt="连接过程中可点击正在连接按钮取消">
  <img src="docs/zh/quick.png" width="31%" alt="托盘快捷面板，含连接状态、三项电量、音量滑块和聆听模式">
</p>

| 操作 | 效果 |
| --- | --- |
| 展开电池详情 | 查看最近 1 小时或 24 小时的电量变化，悬停查看实测值。耳机持续放电并积累足够读数后可查看预计剩余续航 |
| 打开充电盒 | 查看左右耳和充电盒电量。关闭自动连接时可点「连接」，开启后自动尝试连接 |
| 点击「正在连接」 | 取消这次连接。连接成功时，原弹窗切换到控制面板并停留 5 秒 |
| 左键点击托盘图标 | 快捷面板从托盘位置弹出。再次点击图标或点击面板外部即可收起 |
| 拖动滑块 | 直接调节 Windows 系统音量，右侧同步显示百分比 |
| 点击圆形图标 | 切换耳机支持的聆听模式。耳机尚未佩戴时，按钮变暗并提示「需佩戴耳机」 |
| 点击绿色「已连接」 | 断开连接。未连接时，将鼠标移到状态按钮上可重新连接 |
| 右键点击托盘图标 | 选择「设置」打开完整界面 |

## 电量与声音传输

<p align="center">
  <img src="docs/zh/battery.png" width="38%" alt="电池详情显示左右耳电量差、放电曲线和预计续航">
  <img src="docs/zh/sources.png" width="38%" alt="声音传输页分别显示 AirPlay 接收器和蓝牙手机的输入增益">
</p>

**电池详情**可切换左耳、右耳和充电盒。充电盒有时不回报电量，可以把一只耳机放回盒内，保持开盖再看。没有读数不代表电量为零。

**声音传输**可以让手机和电脑的声音一起从 AirPods 播放。先确认页面顶部的默认输出是 AirPods，再选择一种方式。

- **蓝牙**：在 Windows 中配对手机，再在「声音传输」里连接。声音小时先检查手机媒体音量，支持独立增益的设备可从 0 dB 逐档调高。出现失真时调低增益。
- **AirPlay**：按提示下载并启动接收器。让 iPhone 和电脑连到同一局域网，在控制中心的播放器里选择「super-airpods」。带蓝牙图标的电脑名称走蓝牙。接收器运行中只说明它在等待连接。

## 首次安装

1. 下载 [super-airpods.exe](https://github.com/Liu223344/super-airpods/releases/download/0.6.0/super-airpods.exe)。这是完整安装包，无需预装 WPods 或下载源码。安装包未签名，请核对下载来源及下方校验值。
2. 使用管理员权限运行安装向导。super-airpods 沿用旧版的安装标识，会覆盖已有版本。0.5.4 或更早的版本仍检查原项目，请手动下载并安装新版。
3. 按向导完成安装，如提示重启请重启。首次打开时阅读欢迎页，在 Windows 蓝牙设置中配对 AirPods。
4. 右键托盘图标进入「设置」，在 Windows 设置页找到「AirPods 充电盒弹窗」和「打开充电盒时连接」。想手动决定何时连接，就关闭后者并从弹窗点「连接」。

<details>
<summary>核对安装包 SHA-256</summary>

在安装包所在文件夹打开 PowerShell，运行以下命令。

```powershell
Get-FileHash .\super-airpods.exe -Algorithm SHA256
```

`0.6.0` 的校验值为

```text
dc16ed0b0b7f46f102563e29e5a5774dd297e74f81313d29ad4d2392776a95c3
```

</details>

## 心率记录与悬浮窗

连接支持心率测量的 AirPods Pro 3，在「Windows 设置 → 心率」中开启测量。心率记录保存在本机。

<p align="center">
  <img src="docs/zh/heart.png" width="38%" alt="心率测量开关、实时读数与悬浮窗设置">
  <img src="docs/zh/history.png" width="38%" alt="心率记录放大至五分钟，最新值为 72，悬停位置的历史读数为 87">
</p>

- **查看趋势**。默认显示 00:00 至 24:00 的记录。鼠标移到曲线上，红色提示框会显示对应时间和心率，左上角始终保留最近一次测量值和时间。
- **跟随最新心率**。点击 ▶ 从全天切到最近 5 分钟，或沿用当前缩放范围。点击 ⏸ 暂停跟随，测量和记录继续进行。
- **查看其他时段**。用「−」「+」缩放时间轴，放大后拖动滑块或曲线即可回看。手动拖动会暂停跟随。
- **在屏幕上显示心率**。透明悬浮窗支持曲线加数字或仅数字，可调整位置、大小、颜色和置顶状态。

| 曲线与数字 | 仅数字 |
| :---: | :---: |
| <img src="docs/zh/trend.png" width="230" alt="透明心率曲线和 72 BPM"> | <img src="docs/zh/bpm.png" width="230" alt="按心率区间着色的 128 BPM"> |

[备份与还原心率记录](#备份与还原心率记录) · 截图均为演示数据，心率读数仅供参考。

## 版本更新

已安装 0.5.5 或更高版本的用户可以在软件中检查更新，也可以下载本页的安装包覆盖安装。

从 0.5.5 开始，后台服务启动时检查一次，之后每 5 小时向 [Liu223344/super-airpods](https://github.com/Liu223344/super-airpods/releases) 查询最新正式版。也可以右键托盘图标，打开「设置 → Windows 设置 → 更新」，点击「检查更新」。

检查只读取版本信息。从 0.5.8 起，点击「下载更新」后可查看进度和百分比，点击圆环可取消下载。**下载完成后，只有点击「安装」才会开始安装。** 如果检查后安装包发生变化，需要重新确认。关闭提示、重启应用或重启电脑均不会自动安装。更新会短暂中断蓝牙，请避开通话或游戏。

## 更多设置

<p align="center">
  <img src="docs/zh/home.png" width="31%" alt="耳机主页，包含电量、聆听模式和麦克风选项">
  <img src="docs/zh/controls.png" width="31%" alt="控制页，包含耳机柄按压速度、按住时长和对话感知">
  <img src="docs/zh/mixer.png" width="31%" alt="混音器，包含输入和输出设备及各自音量">
</p>

从左到右依次为耳机主页、耳机柄控制和混音器。截图由程序的中文演示模式生成，电量、音量及设备名称均为示例。实际选项取决于耳机型号、固件和电脑蓝牙适配器。

## 兼容性与常见问题

**AirPods 2、Pro 和 Max 能用吗？**

项目支持 AirPods、AirPods Pro 和 AirPods Max 系列的电量显示。AirPods 2 没有主动降噪，软件无法添加此功能。Max 使用头戴检测。各代机型的功能差异见[英文兼容性说明](README.en.md#supported-airpods)。

**打游戏时能边听边开麦吗？**

AirPods Pro 2、Pro 3 和 AirPods 4 等支持立体声麦克风通道的型号，可在游戏里选择 `Headset (A2DP, …)` 作为输入。较早机型使用 Windows 免提通道时，开麦后播放声音可能变成单声道。要保持立体声，也可以将游戏输入改为电脑自带麦克风。

**Windows 能听歌，软件却显示控制未就绪？**

Windows 的音频连接和耳机控制通道可以处于不同状态。请按首页提示处理。

- **蓝牙已交回 Windows · B2**。后台服务在多次接管失败后切回了系统驱动。将双耳放回盒中并合盖，等 Windows 显示耳机断开。必要时点「重新检测耳机连接」。准备好有线鼠标或触控板，点「重新接管蓝牙适配器」并确认。切换驱动会让所有蓝牙设备短暂断开。等接管完成后再取出耳机连接。
- **Windows 已连接，控制未就绪**。如果有「重试控制连接」按钮，可单独重试耳机控制通道，无需断开音频。反馈问题时请附上显示的 AAP 错误码。
- **受限模式 · B3**。完整功能需要兼容的 USB 蓝牙适配器，包括部分内置型号。无需反复重新配对。

**为什么从 Windows 设置点连接后又断开？**

手动连接模式会尝试断开开盒前后约 5 秒内由其他程序发起的新连接。建议直接点击开盒弹窗里的「连接」。本版启动时还可能沿用旧版配置，重启后可再次确认设置。

**安装程序提示后台服务配置失败或错误 1115？**

请先保存提示框所列的安装日志。若日志中的 1115 是 [Windows 系统错误码](https://learn.microsoft.com/zh-cn/windows/win32/debug/system-error-codes--1000-1299-)，表示系统正在关机。请等 Windows 完整启动后再试。若蓝牙外设也出现异常，优先按下方方式恢复。提交 [Issue](https://github.com/Liu223344/super-airpods/issues/new) 时请附上耳机型号、Windows 版本、蓝牙适配器型号、错误代码及相关日志片段，并遮盖用户名、蓝牙地址等个人信息。

## 备份与还原心率记录

打开「Windows 设置 → 心率 → 心率记录」，点击「导出心率」保存全部日期的数据。CSV 文件包含日期、时间和每分钟心跳次数（Date,Time,BPM），未经加密，请保存在应用目录以外的安全位置。点击「导入心率」可合并备份，重复导入同一份文件不会增加重复记录。

有记录时，交互式卸载会先询问是否导出。选择「取消」或导出失败会停止卸载。

## 卸载与恢复

安装程序包含客户端、后台服务和 USBip 组件。在兼容设备上，后台服务通过 WinUSB 接管蓝牙适配器，再将它作为虚拟适配器交回 Windows。仅退出托盘程序不会撤销驱动配置。

1. 如果蓝牙键鼠失灵，先使用有线键鼠或触控板。
2. 在应用内打开「Windows 设置」，点击最下方的「卸载 super-airpods」，再点击「确认卸载」打开卸载向导。要保留心率记录，请在询问是否删除设置和记录时选择「否」。
3. 如果应用无法启动，打开 Windows「设置 → 应用 → 已安装的应用」（Windows 10 为「应用和功能」），找到 **super-airpods**（旧版为 **wair-pods**），选择「卸载」。卸载程序会尝试恢复 Windows 原有的蓝牙驱动。
4. 重启电脑并检查蓝牙。如果仍有异常，请记录设备管理器中的错误代码，并使用电脑厂商提供的对应型号蓝牙驱动进行修复。

## CLI 与 MCP

先在同一 Windows 登录会话中启动本次构建的 `wair-pods.exe`。以下命令在项目根目录执行，安装后也可以从安装目录运行 `wair-cli.exe`。

```powershell
.\target\debug\wair-cli.exe devices
.\target\debug\wair-cli.exe connect 001122334455  # 替换成 devices 返回的地址
.\target\debug\wair-cli.exe status
.\target\debug\wair-cli.exe battery
.\target\debug\wair-cli.exe mode anc              # off, transparency, adaptive, anc
.\target\debug\wair-cli.exe disconnect
```

设备命令向标准输出写入 JSON。退出码 0 表示查询成功或请求已提交，1 表示操作失败，2 表示参数有误。连接和断开异步执行，可用 `status` 确认结果。未连接时返回 `connected: false`，电量未知时为 `null`，`batteryCached` 表示沿用上次读数。

安装向导、应用、CLI 和 MCP 均支持英语（`en`）、简体中文（`zh-CN`）、繁体中文（`zh-TW`）、日语（`ja`）、韩语（`ko`）、德语（`de`）、法语（`fr`）、西班牙语（`es`）和意大利语（`it`）。首次交互式安装时，在许可协议前选择语言。已有的语言设置不会被覆盖，之后可在「Windows 设置 → 外观与快捷键 → 语言」中更改。

CLI 和 MCP 的帮助、错误及工具说明按以下优先级选择语言：`--lang`、环境变量 `WAIR_LANG`、托盘语言设置、Windows 显示语言。例如，运行 `wair-cli --lang ja --help`，或将 MCP 客户端的 `args` 设为 `["mcp", "--lang", "ja"]`。工具名、JSON 字段和参数枚举值不随语言变化。

在支持 stdio 的 MCP 客户端配置中填写可执行文件的绝对路径。下面使用默认安装路径。

```json
{
  "mcpServers": {
    "super-airpods": {
      "command": "C:\\Program Files\\wair-pods\\wair-cli.exe",
      "args": ["mcp"]
    }
  }
}
```

工具包括 `list_devices`、`get_status`、`get_battery`、`connect`、`disconnect`、`set_listening_mode`。

## 从源码构建

使用 Windows x64、Rust stable MSVC 工具链和 Windows SDK。详细依赖见[构建说明](README.en.md#building-from-source)。

打包需要 Inno Setup 6（如 6.7.3）或 7。仓库[自带简繁中文语言文件](installer/Languages/README.md)，无需手动安装。请保留编译器自带的英文、日文、韩文、德文、法文、西班牙文和意大利文语言文件。`build.ps1` 会在构建前优先查找文件齐全的 7，再查找 6；如果都不可用，会列出缺失文件。

```powershell
git clone https://github.com/Liu223344/super-airpods.git
Set-Location super-airpods
cargo build --locked
cargo test --locked
.\build.ps1
```

复现 0.6.0 时，请在构建前切换到标签 `0.6.0`。主安装包为 `dist\super-airpods.exe`。

## 项目来源与许可

super-airpods 由 [Liu223344](https://github.com/Liu223344) 基于 [Yurcek/wair-pods](https://github.com/Yurcek/wair-pods) v0.5.4 定制，主要改动集中在托盘交互、弹窗动画和手动连接流程。感谢原作者及[各位贡献者](README.en.md#credits-and-license)。本仓库独立维护，0.6.0 同时提供内容相同的 `wair-pods-Setup.exe` 供旧版自动更新。

项目按 [GPL-3.0](LICENSE) 发布，第三方组件及许可见 [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt)。本项目与 Apple Inc. 无隶属关系，未获其赞助或认可。AirPods 等商标归各自权利人所有。
