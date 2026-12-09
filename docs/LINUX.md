# OpenRevo Linux 适配（预览版）

> 实测环境：MECHREVO JIAOLONG Series-X6DR55xx-B2（Ryzen 7 8840HX + RTX 5060 Laptop），
> CachyOS / kernel 7.3.1，niri（Wayland），2026-11-07。

![OpenRevo Linux 预览](./screenshots/linux_preview.png)

## 1. 架构

Linux 端口复用 `openrevo-core` 的业务逻辑与现有 React UI，只替换平台层：

```
Tauri UI
   │  Unix socket（JSON lines）
   ▼
openrevo-ec-daemon（root）
   │  /proc/acpi/call（acpi_call 内核模块）
   ▼
\_SB.INOU.ECRR / ECRW
   │  ACPI firmware method
   ▼
MMIO 0xFED50000 + EC 地址（0x0000..=0x0FFF）
   ▼
Uniwill EC（风扇、温度、功耗墙、电池、RGB）
```

选择守护进程而不是让 UI 直接读写 EC：

- `acpi_call` 需要 root/CAP_SYS_ADMIN；
- UI/WebKit 保持非特权运行；
- 守护进程统一做地址校验（`0x0000..=0x0FFF`，与 DSDT 的 `_CRS` 窗口一致），并串行化 EC 访问；
- 与 Windows 端 `UWACPIDriver.sys` 的安全边界思路一致。

Windows 专属模块（WMI、kernel driver、Win32 hook、UEFI NVRAM、mscms/GDI 等）在 Linux 上通过
`#[cfg]` 关闭，并由最小 stub 保持命令层 API 稳定。`openrevo-core` 已可在 Linux 上 0 错误编译。

## 2. 前置依赖

- Rust stable、Node.js >= 18、pnpm
- Tauri v2 Linux 依赖：`webkit2gtk-4.1`、`gtk3`、`libayatana-appindicator`
- **acpi_call 内核模块（必须匹配当前内核）**
- 刷新率读取/切换：当前使用 niri IPC；其他合成器回退到 DRM sysfs（只能读到分辨率）

### 2.1 构建 acpi_call

很多发行版的 `acpi_call` 包只针对默认内核构建。以 CachyOS 7.3.1 为例，仓库包是给
`7.2.14-arch1-1` 构建的，无法加载。使用仓库内脚本从源码构建：

```bash
sudo ./packaging/linux/build_acpi_call.sh
```

脚本会：

1. 克隆 `mkottman/acpi_call`；
2. 做 kernel 7.x 兼容修补（`linux/acpi.h`、`proc_ops`）；
3. 用 `LLVM=1` 编译（CachyOS 内核由 clang 构建）；
4. 安装到 `/usr/local/lib/openrevo/acpi_call.ko`。

也可以自行构建/安装，并通过 `OPENREVO_ACPI_CALL_KO=/path/to/acpi_call.ko` 指定。

## 3. 构建

```bash
pnpm install
pnpm build                     # 生成 dist/

cd src-tauri
cargo build --release --features custom-protocol -p open-revo
cargo build --release -p openrevo-core --bin openrevo-ec-daemon
```

开发模式（debug 构建默认连接 Vite 1420）：

```bash
pnpm dev
cd src-tauri
OPENREVO_EC_SOCKET=/run/openrevo/ec.sock \
  sudo ./target/debug/openrevo-ec-daemon   # 另一个终端
OPENREVO_EC_SOCKET=/run/openrevo/ec.sock \
  ./target/debug/open-revo
```

## 4. 安装与运行

```bash
sudo ./packaging/linux/install.sh
open-revo
```

`install.sh` 会安装：

- `/usr/local/bin/open-revo`
- `/usr/local/bin/openrevo-ec-daemon`
- `/etc/systemd/system/openrevo-ec-daemon.service`
- `/usr/share/applications/openrevo.desktop`
- 创建 `openrevo` 组，并把 `sudo` 调用者加入该组

首次安装后需要重新登录，组权限才会生效。守护进程 socket 默认是
`/run/openrevo/ec.sock`（0660，root:openrevo）。

### 环境变量

| 变量 | 说明 |
| --- | --- |
| `OPENREVO_EC_SOCKET` | 守护进程 socket 路径，默认 `/run/openrevo/ec.sock` |
| `OPENREVO_EC_DEV=1` | 开发模式，socket 权限改为 0666 |
| `OPENREVO_ACPI_CALL_KO` | 指定手工构建的 `acpi_call.ko`；文件不存在时回退 `modprobe` |
| `OPENREVO_EC_READ_METHOD` | ACPI 读方法，默认 `\_SB.INOU.ECRR` |
| `OPENREVO_EC_WRITE_METHOD` | ACPI 写方法，默认 `\_SB.INOU.ECRW` |

## 5. 功能矩阵

| 功能 | 状态 | 说明 |
| --- | --- | --- |
| 机型识别（DMI） | ✅ | 读取 `/sys/class/dmi/id/*`，命中内置 `JIAOLONG` 档案 |
| EC 项目 ID / 能力位 | ✅ | 0x740 = 0x1A，能力位读取正常 |
| CPU / GPU 温度 | ✅ | EC 0x43E / 0x44F，以及 hwmon |
| 风扇 RPM | ✅ | EC 0x464/65、0x46C/6D |
| 性能模式 / PL1/PL2/PL4 | ✅（EC 读写通道已验证） | 启动恢复可能重放已保存模式 |
| 一键强冷 | ✅（EC 读写通道已验证） | 通过 EC trigger 寄存器 |
| 电池电量 / AC 状态 | ✅ | `/sys/class/power_supply` |
| 屏幕亮度 | ✅ | `/sys/class/backlight` |
| 显示器枚举 / 刷新率 | ✅（niri） | `niri msg --json outputs`，支持 180Hz/60Hz 切换 |
| 系统托盘 | ✅ | Tauri + libayatana-appindicator |
| 主界面 / 遥测 | ✅ | 实测 UI 正常渲染 |
| 键盘背光（单区 EC） | ✅ | 开关、4 档亮度、单色/彩虹；写入 0x78C + 0x767 触发 |
| Per-Key / 4-Zone USB HID 灯效 | ⏳ | 第二阶段：hidraw 接入 ITE 8291/8297 |
| BLE 水冷 | ⏳ | 第二阶段：BlueZ/btleplug |
| OSD 窗口 | ⏳ | Linux 下暂时禁用（niri/Wayland 下 tao 窗口创建会 panic） |
| 全局键盘钩子 / 快捷键 | ⏳ | 需要 evdev/uinput 或合成器快捷键 |
| 摄像头/麦克风/Wi-Fi/蓝牙开关 | ⏳ | 映射到 udev/rfkill/PipeWire |
| 色准 / ICC | ⏳ | 需要 colord/DRM 后端 |
| GPU MUX 切换 | ⏳（安全锁） | 未实现，禁止纯核显模式以免黑屏 |
| 开机自启 | ⏳ | XDG autostart |
| 官方控制中心接管 | — | Windows 专属概念 |

### 已知限制

- 当前只实现 **Uniwill/INOU** 通道；宝龙达 BLD、IP3、Legacy MULong 机型尚未接入 Linux。
- 电池充电上限：本机 EC 能力位 `SupportByte2(0x766) & 0x40 == 0`，固件未声明该能力，UI 会显示不支持。
- 自定义风扇曲线：本机在当前模式下读取 0x0F00–0x0F5F 风扇表为 0，尚未验证曲线写入。
- debug 构建必须配合 `pnpm dev`；release 构建才内嵌 `dist`。
- 刷新率切换依赖 niri IPC；其他桌面环境目前只能读取（DRM 回退）。

## 6. 安全

- 只调用固件公开的 `\_SB.INOU.ECRR/ECRW`，不直接 mmap `/dev/mem`；
- 守护进程拒绝 `0x0FFF` 以上的地址；
- 写操作按请求串行执行；UI 侧仍有既有的 Hardware Blast Shield；
- GPU MUX / UEFI NVRAM 等不可逆操作在 Linux 上默认拒绝；
- 如出现异常，`sudo systemctl stop openrevo-ec-daemon` 即可立即切断所有 EC 访问。

## 7. 当前代码改动概览

- `openrevo-core`：新增 Linux EC IPC、Linux 平台模块与 Windows 模块门控；
- `openrevo-ec-daemon`：新的 root 守护进程；
- `src-tauri`：Linux 下复用 core 模块，Windows 专属 UI 模块按需门控；
- `system/display_linux.rs`：niri + DRM 显示器后端；
- `system/power/status_linux.rs`、`process_linux.rs`、`switches_linux.rs` 等：sysfs/proc 实现或安全 stub；
- `packaging/linux/`：systemd 单元、桌面文件、安装脚本、acpi_call 构建脚本。
