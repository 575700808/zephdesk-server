<p align="center">
  <img src="docs/zephdesk-logo.svg" width="96" alt="ZephDesk logo"/>
</p>

# ZephDesk Server

ZephDesk Server 基于 [RustDesk Server](https://github.com/rustdesk/rustdesk-server) 1.1.16（AGPL-3.0）修改，
并增加了 **MUST_LOGIN JWT 支持**（配合 ZephDesk Server Pro 的账号体系做登录鉴权）。

> 本项目与 RustDesk 官方无任何关联。部分源码来自 RustDesk 开源项目（AGPL-3.0）。

## 为什么存在
ZephDesk = 自建的远程桌面解决方案：
- **ZephDesk**（客户端）：基于 RustDesk 客户端源码，品牌化为 ZephDesk
- **ZephDesk Server**（本仓库）：hbbs / hbbr 服务端（基于 RustDesk Server 1.1.16）
- **ZephDesk Server Pro**：自研的 API + Web 控制台（账号、权限、地址簿、审计、策略等）

## 构建
```bash
cargo build --release
```
生成：hbbs / hbbr / rustdesk-utils

## 改动（相对官方）
- `src/mustlogin.rs`：MUST_LOGIN JWT 支持（环境变量 `RUSTDESK_API_JWT_KEY`），配合 `--must-login Y` 强制 Web 客户端登录后才能连接
- `src/rendezvous_server.rs`：
  - **WebSocket（:21118）完整支持**：punch 请求可经 WS 到达，punch/relay 应答优先经 WS 回传（原版只走 UDP，Web 客户端永远收不到）
  - **在线状态查询（OnlineRequest）**：WS 通道补齐处理分支，Web 客户端地址簿卡片的在线状态点可正常变绿
  - punch 去重记录、must-login 挂钩等

## 与 WebClient2 的配套
本仓库的 hbbs 与 [ZephDesk Server Pro](https://github.com/575700808/zephdesk-server-pro) 的
`/webclient2` Web 客户端配套使用：卡片平台图标、主机名行、在线状态点、登录鉴权均依赖上述改动。

## 许可
AGPL-3.0（同 RustDesk 上游）
