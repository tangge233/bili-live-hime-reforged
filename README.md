# 哔哩直播姬（重铸）

[![GitHub License](https://img.shields.io/github/license/Rsplwe/bili-live-hime?style=flat-square)](https://github.com/Rsplwe/bili-live-hime/blob/main/LICENSE) [![GitHub Workflow Status](https://img.shields.io/github/actions/workflow/status/Rsplwe/bili-live-hime/publish-to-manual-release.yml?branch=main&style=flat-square)](https://github.com/Rsplwe/bili-live-hime/actions/workflows/publish-to-manual-release.yml)

官方直播姬的轻量化替代工具，支持 Linux / macOS。

界面采用窄竖条直播控制台：开播、推流信息与实时弹幕常驻同屏，账号、房间管理与设置收进二级侧边面板；弹幕也可拆分为独立悬浮窗。

> [!WARNING]
> 原则上获取推流码需满足粉丝数≥5000人条件（见[受限原因](https://www.bilibili.com/blackboard/activity-pSrb2KQb6G.html)），但部分平台客观情况无法在 B 站开播（Linux 无官方客户端）。
>
> Windows 有官方直播姬客户端，请直接使用官方客户端；本软件不提供 Windows 支持。
>
> 本软件仅适用于在官方生态受限的平台使用，并需要严格遵守 B 站官方直播规范，并且自行承担可能的封禁风险。
>
> 如果您有专业开播接入需求，请使用[官方开放平台实现](https://open.bilibili.com/doc/4/2e018d85-a96e-9deb-dcd6-478fb06cb5b2)。

## 技术栈

- Vue 3 + Vite + TypeScript
- Nuxt UI 4 + Tailwind CSS 4
- Pinia
- Tauri 2（Rust）

## 已支持的功能

### 直播

- [x] 获取 RTMP / RTMPS / SRT 推流地址及流密钥，按加密强度自动排序
- [x] 直播间信息修改（标题、分区）
- [x] 直播公告修改
- [x] 直播间封面修改
- [x] 启动时与哔哩哔哩同步直播状态，并定时轮询校正

### 弹幕

- [x] 直播间弹幕推送
- [x] 观众进入提示
- [x] 打赏礼物推送
- [x] SuperChat 提示
- [x] 大航海开通提醒
- [x] 弹幕发送
- [x] 进场 / 礼物消息筛选与清空
- [x] 观众人次与在线人数显示
- [x] 在线榜单
- [x] 点击弹幕用户名快捷禁言 / 设为房管

### 房间管理

- [x] 房管任命与撤销
- [x] 禁言名单（搜索用户、永久禁言、撤销）
- [x] 全局禁言（荣耀等级 / 粉丝勋章 / 全员，含倒计时）
- [x] 屏蔽词

### 界面与系统

- [x] 深色模式
- [x] 弹幕悬浮窗（透明度、字号、鼠标穿透、位置记忆）
- [x] 托盘常驻，关闭主窗口可最小化到托盘
- [x] 全局快捷键

### 推流转发

- [x] 本地推流转发：OBS 推流到本机，自动选择加密推流地址转发
- [x] OBS 推流自动开播 / 停播自动下播

## 使用说明

1. 登入哔哩哔哩账号（扫码 / Cookie）
2. 获取直播间推流地址与流密钥
3. 将推流信息填入 OBS / 其他推流软件

### 推流转发

在设置中打开「本地推流转发」后，OBS 服务器填写 `rtmp://127.0.0.1:1935/live`，
串流密钥填写设置中的密钥（默认 `hime`）。程序会接收 OBS 推流并转发到哔哩哔哩下发的
推流地址。转发需要系统已安装 `ffmpeg`，监听仅绑定 `127.0.0.1`。

监听端口与串流密钥均可在设置中修改，修改后转发会自动重启。

### 全局快捷键

| 快捷键               | 功能              |
| -------------------- | ----------------- |
| `Ctrl/⌘ + Shift + H` | 显示 / 隐藏弹幕窗 |
| `Ctrl/⌘ + Shift + L` | 开始 / 停止直播   |
| `Ctrl/⌘ + Shift + M` | 显示主窗口        |

## 下载

### 预编译版本

- [Release](https://github.com/Rsplwe/bili-live-hime/releases/latest)

### 从源码运行

#### 构建依赖

- **Node.js** `^20.19.0` 或 `>=22.12.0`（建议 22 LTS+）
- **pnpm**
- **Rust**（stable）
- **ffmpeg**（仅使用推流转发功能时需要）

Linux 还需要以下系统库：

```bash
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file \
  libxdo-dev libssl-dev libayatana-appindicator3-dev librsvg2-dev
```

#### Clone

```bash
git clone https://github.com/Rsplwe/bili-live-hime.git
cd bili-live-hime
pnpm install
```

#### 开发模式

```bash
pnpm tauri dev
```

#### 构建发布版本

```bash
pnpm tauri build
```

构建产物位于 `src-tauri/target/release/` 或 `src-tauri/target/release/bundle/`。

## 参考项目

- [**SocialSisterYi/bilibili-API-collect**](https://github.com/SocialSisterYi/bilibili-API-collect)
