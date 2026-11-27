# Waydroid（Android 容器）配置与抖音实测记录

> 2026-11-27 重装实测：Android 13（LineageOS 20）+ `libndk_translation` + `Pixel 7` 机型伪装，验证抖音视频播放与小游戏兼容性。

## 软件包（已在 `packages/others.toml` 声明）

| 组件 | 来源 | 作用 |
|---|---|---|
| `waydroid` | `extra` | Android 容器运行时 |
| `waydroid-image` | `archlinuxcn` | LineageOS 20（Android 13）`x86_64` 镜像 |
| `waydroid-script-git` | AUR（`casualsnek/waydroid_script`） | 注入 `libndk` 等兼容层 |

## 已应用的修复

1. **容器网络**：`root/etc/nftables.conf` 放行 `iifname "waydroid0" accept`，容器可正常 DHCP 联网（`192.168.240.112`）。
2. **窗口规则**：`niri/config.kdl` 为 `Waydroid|waydroid\.*` 设置浮动比例。
3. **ARM 转译与触控映射**：通过 `waydroid-script` 安装 `-a 13 install libndk`，并在 `/var/lib/waydroid/waydroid.cfg` 开启 `persist.waydroid.fake_touch = *` 及 `Pixel 7`（`panther`）机型伪装属性。
4. **注意 `waydroid-script` 的 `magisk` 模块**：其内置 `https://github.com/mistrmochov/magiskdeltaorig/raw/main/app-release.apk` 链接已失效（返回 HTML），本次未注入 Magisk；宿主机排查可直接使用 `sudo waydroid shell`。

## 实测结论（AMD Ryzen 7 8845H / HawkPoint1）

- **抖音可正常安装、登录与浏览图文/评论**，但以下两项核心功能经实测仍不可用：
  1. **视频只停首帧 / 黑屏**：
     - 默认 `ro.hardware.gralloc=gbm` + `ro.hardware.egl=mesa` 下，视频与直播画面呈黑屏（音频可输出）；
     - 切换 `ro.hardware.gralloc=default` + `ro.hardware.egl=swiftshader` 后可见首帧画面，但视频仍停留在首帧不推进（日志可见 `SurfaceTextureOpt: find symbols failed` 与 `AudioFlinger: BUFFER TIMEOUT`）。
  2. **抖音小游戏（《梦幻消除战》）打开失败**：
     - 在 `mesa` 与 `swiftshader` 两种渲染后端下，点击后均弹出「小游戏加载失败 点击重试」；
     - `com.ss.android.ugc.aweme:minigame0` 日志表现为 `SoLoader.native_android_link_namespace` 缺失以及 `TmaJsThread-1`/`TmaJsThread-3` 异常结束（`No such thread for suspend`）。

## 若要再次卸载清理

```bash
waydroid session stop
sudo systemctl disable --now waydroid-container
sudo pacman -Rns waydroid waydroid-image waydroid-script-git libgbinder libglibutil python-gbinder lxc
sudo rm -rf /var/lib/waydroid ~/.local/share/waydroid
```
