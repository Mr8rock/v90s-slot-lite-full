# Slot 封面下载工具

在此目录使用 Go 1.24 或更高版本编译。H700 掌机使用 Linux ARM64，打包时把生成文件放到卡上的 System/slot-art，与 System/slot 一起更新。

```sh
CGO_ENABLED=0 GOOS=linux GOARCH=arm64 go build -trimpath -ldflags="-s -w" -o slot-art .
```

工具从 Slot 官方图库获取索引，按 ROM 的 CRC 匹配实物标签或游戏 Logo，并将 WebP 转为 PNG。前端内置的索引副本放在 assets/official-art.tsv。掌机从私有临时目录运行下载工具，可用于带有 noexec 挂载选项的存储卡。
