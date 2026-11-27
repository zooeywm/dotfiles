# Waydroid（Android 容器 + 抖音）配置与复现

> 2026-11-27 配置完成：Android 13（LineageOS 20）+ `libndk_translation` + 抖音 64 位官方版（支持抖音小游戏）。

## 软件包（已在 `packages/others.toml` 声明）

| 组件 | 版本 / 来源 | 作用 |
|---|---|---|
| `waydroid` | `1.6.3-1`（extra） | Android 容器运行时 |
| `waydroid-image` | `20.0_20260927-1`（archlinuxcn） | LineageOS 20（Android 13）x86_64 镜像 |
| `waydroid-script-git` | AUR（`casualsnek/waydroid_script`） | 注入 ARM 转译层（`libndk_translation`） |

## 关键修复（本机遇到并已解决的问题）

1. **容器 DHCP 网络不通**：`root/etc/nftables.conf` 的 `table inet archwm` `input` 链（`policy drop`）此前只放行了 `virbr0`/`podman0`，拦截了 `waydroid0` 的 DHCP 广播（`0.0.0.0 -> 255.255.255.255:67`）。已补充 `iifname "waydroid0" accept`，容器可自动获取 `192.168.240.x` IP 并正常联网。
2. **ARM 转译与抖音版本选择（AMD Ryzen 7 8845H）**：
   - `libhoudini`（Intel 转译器）在 AMD 平台上拉起抖音会立即在 `lynx-card-servi` 报 `SIGSEGV`（`rax=dead1007`）；
   - `libndk_translation`（Google NDK 转译器）配合 **32 位抖音** 会在点击“同意”加载组件时撞破 32 位 4GB 虚拟地址空间上限（`mmap failed: Out of memory`）；
   - **`libndk_translation` + 64 位官方抖音（`arm64-v8a`）** 可正常进入推荐流与小游戏子进程（`com.ss.android.ugc.aweme:miniappX`），并开启 `persist.waydroid.fake_touch = "*"` 让鼠标点击映射为触屏事件。
3. **OverlayFS 挂载冲突排查**：若容器曾异常崩溃，残留的 LXC 挂载命名空间进程（如 `crash_dump64`）可能占着 `/var/lib/waydroid/overlay_rw`，导致重启报 `upperdir is in-use` 并把 `/var/lib/waydroid/waydroid.cfg` 的 `mount_overlays` 改成 `False`。需杀掉占用 `overlay_rw` 的残留进程并改回 `mount_overlays = True` 后再重启 `waydroid-container.service`。

## 新机一次性初始化步骤（包与系统配置部署完成后）

```bash
# 1. 初始化 Waydroid 镜像
sudo waydroid init -i /usr/share/waydroid-extra/images

# 2. 注入 Android 13 的 libndk_translation（AMD 平台推荐）
sudo systemctl stop waydroid-container
sudo python3 /opt/waydroid-script/main.py -a 13 install libndk
sudo systemctl start waydroid-container

# 3. 通过 niri 启动会话（继承 WAYLAND_DISPLAY / 输入法环境）并启用鼠标转触屏
niri msg action spawn -- waydroid session start
waydroid prop set persist.waydroid.fake_touch "*"

# 4. 下载抖音官方 64 位 APK（https://www.douyin.com/downloadpage/app）并安装
waydroid app install ~/Downloads/douyin.apk
waydroid app launch com.ss.android.ugc.aweme
```
