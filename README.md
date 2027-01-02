<p align="center">
  <a href="https://github.com/575700808/zephdesk-server/blob/main/LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-blue.svg"/></a>
  <img src="https://img.shields.io/badge/hbbs%20%2B%20hbbr-Rust-orange.svg"/>
</p>

<p align="center">
  <img src="docs/zephdesk-logo.svg" width="96" alt="ZephDesk logo"/>
</p>

> **本仓库是 [ZephDesk](https://github.com/575700808/zephdesk) 系列的一部分**（ZephDesk Server）。
> 基于 RustDesk Server 1.1.16（AGPL-3.0）修改，增加了 MUST_LOGIN JWT 支持。
> 详见 [README_ZEPHDESK.md](README_ZEPHDESK.md)。

## 增强（2027-01）

- **SecureTcp KX v1**：连接握手加密（X25519 + ed25519 签名 + 方向分离密钥）；官方 RustDesk 1.5.5 客户端走 v0 自动兼容
- **ACL punch 强制**：打洞前查 API 权限（`/api/peer_access`），无权限拒绝；fail-open 设计
- 与 ZephDesk API 同 compose 部署（hbbs + hbbr 同容器双进程）
> 与 RustDesk 官方（Purslane Tech Pte. Ltd.）**无任何隶属、合作或背书关系**；
> "RustDesk" 仅作来源描述（描述性引用）。以下为上游原始 README。

# RustDesk Server Program

[![build](https://github.com/rustdesk/rustdesk-server/actions/workflows/build.yaml/badge.svg)](https://github.com/rustdesk/rustdesk-server/actions/workflows/build.yaml)

[**Download**](https://github.com/rustdesk/rustdesk-server/releases)

[**Manual**](https://rustdesk.com/docs/en/self-host/)

[**FAQ**](https://github.com/rustdesk/rustdesk/wiki/FAQ)

[**How to migrate OSS to Pro**](https://rustdesk.com/docs/en/self-host/rustdesk-server-pro/installscript/#convert-from-open-source)

Self-host your own RustDesk server, it is free and open source.

## How to build manually

```bash
cargo build --release
```

Three executables will be generated in target/release.

- hbbs - RustDesk ID/Rendezvous server
- hbbr - RustDesk relay server
- rustdesk-utils - RustDesk CLI utilities

You can find updated binaries on the [Releases](https://github.com/rustdesk/rustdesk-server/releases) page.

If you want extra features, [RustDesk Server Pro](https://rustdesk.com/pricing.html) might suit you better.

If you want to develop your own server, [rustdesk-server-demo](https://github.com/rustdesk/rustdesk-server-demo) might be a better and simpler start for you than this repo.

## Installation

Please follow this [doc](https://rustdesk.com/docs/en/self-host/rustdesk-server-oss/)
