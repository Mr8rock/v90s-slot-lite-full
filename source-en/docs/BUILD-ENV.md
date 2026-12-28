# 交叉编译环境说明

本项目在 Windows 上构建 AArch64 目标。工具链本身不进入仓库。

## 所需组件

| 组件 | 版本 | 用途 |
|---|---|---|
| Rust | 1.96（见 `rust-toolchain.toml`） | 编译 |
| `aarch64-unknown-linux-gnu` rust-std | 1.96 | AArch64 标准库 |
| zig | 0.14.1 | AArch64 Linux 链接器（`zig cc -target aarch64-linux-gnu`） |
| host 链接器 | MinGW-w64 或 zig windows-gnu wrapper | 编译 build script |

Windows 无 Visual Studio Build Tools 时，可用 `x86_64-pc-windows-gnu` toolchain +
zig windows-gnu 链接器（过滤 `-Wl,-Bdynamic`/`-lmsvcrt`，补 `-lc -lunwind`），
并用 `zig dlltool` 提供 `dlltool.exe` 别名。

## 构建命令

```sh
export CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER=<host-linker>
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER="zig cc -target aarch64-linux-gnu"
export CARGO_NET_RETRY=10
export CARGO_HTTP_MULTIPLEXING=false

cargo +1.96-x86_64-pc-windows-gnu build --locked --profile device -p slot \
  --no-default-features --features device,panel-4x3 \
  --target aarch64-unknown-linux-gnu
```

产物：`target/aarch64-unknown-linux-gnu/device/slot`

在 ARM64 Linux 原生环境下无需交叉工具链，直接运行 `scripts/build-v90s.sh`。
