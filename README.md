# 哔哩哔哩直播姬（仮）

[![GitHub License](https://img.shields.io/github/license/Rsplwe/bili-live-hime?style=flat-square)](https://github.com/Rsplwe/bili-live-hime/blob/main/LICENSE) [![GitHub Workflow Status](https://img.shields.io/github/actions/workflow/status/Rsplwe/bili-live-hime/publish-to-manual-release.yml?branch=main&style=flat-square)](https://github.com/Rsplwe/bili-live-hime/actions/workflows/publish-to-manual-release.yml)

官方直播姬的轻量化、跨平台替代工具，支持 Windows / Linux / MacOS。

界面采用窄竖条直播控制台：开播、推流信息与实时弹幕常驻同屏，账号、房间管理与设置收进二级侧边面板；弹幕也可拆分为独立悬浮窗。

## 技术栈

- Vue 3 + Vite + TypeScript
- Nuxt UI 4 + Tailwind CSS 4
- Pinia
- Tauri 2

## 已支持的功能

- [x] 获取 RTMP / SRT 推流地址及流密钥
- [x] 支持直播间信息修改 （标题、分区）
- [x] 直播间弹幕推送
- [x] 观众进入提示
- [x] 打赏礼物推送
- [x] 观众人次统计
- [x] 弹幕发送
- [x] 夜间模式
- [x] SuperChat 提示
- [x] 房间管理
  - [x] 房管设置
  - [x] 禁言设置
  - [x] 黑名单设置
  - [x] 屏蔽词
- [x] 在线榜单
- [x] 在线观众/观看人次 显示
- [x] 弹幕悬浮窗（透明度、字号、鼠标穿透、位置记忆）
- [x] 托盘常驻与全局快捷键
- [x] 弹幕用户名快捷禁言 / 房管操作
- [x] SuperChat / 大航海提醒
- [x] 本地推流转发：OBS 推流到本机，自动选择加密推流地址转发
- [x] OBS 推流自动开播 / 停播自动下播
- [x] 启动时与哔哩哔哩同步直播状态

## TODO

- [ ] 直播间封面设置

## 截图

<p align="center">
  <img src="imgs/screen_1.jpg" width="45%" />
  <img src="imgs/screen_2.jpg" width="45%" />
</p>
<p align="center">
  <img src="imgs/screen_3.jpg" width="45%" />
  <img src="imgs/screen_4.jpg" width="45%" />
</p>
<p align="center">
  <img src="imgs/screen_5.jpg" width="45%" />
  <img src="imgs/screen_6.jpg" width="45%" />
</p>

## 使用说明

1. 登入哔哩哔哩账号（扫码 / Cookie）
2. 获取直播间推流地址与流密钥
3. 将推流信息填入 OBS / 其他推流软件

也可以启用「推流转发」：在设置中打开本地转发，OBS 服务器填写
`rtmp://127.0.0.1:1935/live`，串流密钥填写设置中的密钥。程序会接收
OBS 推流并转发到哔哩哔哩下发的地址，转发需要系统已安装 `ffmpeg`。

## 下载

### 预编译版本

- [Release](https://github.com/Rsplwe/bili-live-hime/releases/latest)

### 从源码运行

#### 构建依赖

- **Node.js** ≥ 20.19（建议 22 LTS+）
- **pnpm**
- **Rust**（stable）
- **ffmpeg**（使用推流转发功能时需要）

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

构建产物位于：
`src-tauri/target/release/` 或 `src-tauri/target/release/bundle/`

## 参考项目

- [**SocialSisterYi/bilibili-API-collect**](https://github.com/SocialSisterYi/bilibili-API-collect)
