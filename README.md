 <div align="center">

<img src="resources/logo.svg" width="112" height="112" alt="Argus Logo">

# Argus

**A fast, modern, and informative Windows Task Manager**

<!-- languages:start · node scripts/lang-bar.mjs -->
<p align="center">
  <a href="#argus">简体中文</a> ·
  <a href="readme/README.zh-TW.md">繁體中文</a> ·
  <a href="readme/README.en.md">English</a> ·
  <a href="readme/README.es.md">Español</a> ·
  <a href="readme/README.de.md">Deutsch</a> ·
  <a href="readme/README.ja.md">日本語</a> ·
  <a href="readme/README.ko.md">한국어</a> ·
  <a href="readme/README.fr.md">Français</a> ·
  <a href="readme/README.ru.md">Русский</a> ·
  <a href="readme/README.tr.md">Türkçe</a> ·
  <a href="readme/README.pt-BR.md">Português (Brasil)</a> ·
  <a href="readme/README.uk.md">Українська</a> ·
  <a href="readme/README.ar.md">العربية</a>
</p>
<!-- languages:end -->

<a href="https://argustask.com/">Official Website & Online Demo</a>

[![Latest Release](https://img.shields.io/github/v/release/Ray-lea/Argus?include_prereleases&sort=semver&label=Latest%20Release&color=2f80ed)](https://github.com/Ray-lea/Argus/releases)
[![Downloads](https://img.shields.io/github/downloads/Ray-lea/Argus/total?label=Downloads&color=2ea44f)](https://github.com/Ray-lea/Argus/releases)
[![Platform](https://img.shields.io/badge/Platform-Windows%2010%20%2F%2011%20(x64%20%C2%B7%20ARM64)-0078D4)](#-system-requirements)
[![License](https://img.shields.io/badge/License-AGPL--3.0--or--later-A42E2B?logo=gnu&logoColor=white)](LICENSE)

</div>

<p align="center">
  <a href="https://trendshift.io/repositories/310031?utm_source=trendshift-badge&utm_medium=badge&utm_campaign=badge-trendshift-310031">
    <img src="https://trendshift.io/api/badge/trendshift/repositories/310031/daily" alt="Ray-lea/Argus | Trendshift" width="250" height="55"/>
  </a>
  <a href="https://upstar.dev/r/Ray-lea/Argus">
    <img src="https://upstar.dev/badge/Ray-lea/Argus/day/windows.svg" alt="Upstar: #1 Riser of the Day in Windows, December 6, 2026" width="250" height="55"/>
  </a>
</p>

Argus uses Rust to communicate directly with native Windows APIs and builds its interface with native GPUI Kit components. Its charts flow continuously at the display refresh rate. The project is named after Argus Panoptes, the hundred-eyed giant from Greek mythology.

## ⚡ Argus vs. Windows Task Manager

| | Argus | Windows Task Manager |
| --- | --- | --- |
| Page switching and sorting | 28–52 ms | 127–871 ms |
| Cold startup | 739 ms | 2970 ms |
| Resource history | Retains 30 days by default; lets you inspect the busiest processes at any point in time | Performance charts show the last 60 seconds |
| Hardware readings | CPU temperature (with kernel sensors enabled), power consumption, disk health and SMART attributes | Does not display CPU temperature or disk health |
| Troubleshooting | File usage, ports and connections, resource-leak warnings | Not available; connections and file handles require Resource Monitor |

The timings represent the median time from clicking (or launching the application for cold-start measurements) until the target window is fully displayed on an idle computer. The difference becomes even greater under load: Windows Task Manager sorting can take 2.5 seconds, while Argus remains under 100 ms.

See [the full comparison and measurement methodology](docs/start/comparison.md).

## ✨ Features

### Processes
View processes by application, process tree, list, or distribution. Search across multiple fields, sort by columns such as username, and terminate entire process trees. Select multiple processes to terminate them in bulk or adjust their priority and CPU affinity. Inspect process handles, modules, and threads. The interface also identifies 32-bit, unsigned, unresponsive, and potentially resource-leaking applications.

### Performance
Monitor CPU core utilization, frequency, temperature, and power consumption, as well as network speed, NPU utilization, memory, disk SMART information, and GPU details.

### Historical Insights
Choose a time range and click any point on the charts to see which processes were consuming the most resources at that moment.

### File Usage
Drag a file or folder into the window to identify the processes currently using it.

### Context Menu Controls
Change process priority or enable Efficiency Mode from the context menu. Use [process rules](docs/guide/settings/rules.md) to automatically configure CPU affinity and CPU, I/O, and memory priorities whenever a process starts.

### Connections and Ports
Search by port to find network connections and their associated processes. Connections can be disconnected directly.

### AI Access
Local AI clients can use MCP to read process information, performance data, historical records, services, and startup entries. This feature is disabled by default. See the [usage guide](docs/guide/settings/ai-access.md).

### Services and Startup Items
Start, stop, or delete services and change their startup type. Enable, disable, or remove startup items. The startup page also includes non-system scheduled tasks and supports filtering by location.

### System Tray and Monitoring
The system tray icon can display CPU, memory, GPU, VRAM, disk activity, or NPU usage.

Desktop and taskbar monitors let you drag reading groups in the preview and customize their styles, graphs, colors, and spacing.

Press `Ctrl` + `Alt` + `Esc` to show or hide the window at any time.

### Replace Windows Task Manager
Optionally [replace Windows Task Manager](docs/architecture/task-manager.md) and respond to `Ctrl` + `Shift` + `Esc`. You can also run new tasks and restart Windows Explorer. When running a new task, you can choose from five execution identities.

### Appearance and Languages
Mica materials follow the system accent color and light/dark theme. Argus includes 15 interface languages and supports loading [language plugins](docs/guide/settings/language-plugins.md) from files.

### In-App Updates
Choose between stable and preview releases and view release notes. Background downloads support automatic mirror selection, official mirrors only, and resumable downloads.

### Permissions and Privacy
Standard permissions are sufficient to view all processes. Privileged services and administrator execution can be enabled when needed.

Argus does not include usage telemetry or automatic crash reporting. See the [Privacy Policy](PRIVACY.md#english).

<sub>The demonstrations above are illustrative animations. You can interact with the live demos on the [official website](https://argustask.com/).</sub>

## 📦 Download

> [!IMPORTANT]
> When upgrading from v0.7.0 or earlier, manually download and run [v0.9.2](https://github.com/Ray-lea/Argus/releases/tag/v0.9.2) first, then upgrade to the latest version. If you use the installer edition, complete the v0.9.2 installation and launch it once before upgrading.

Download the latest version from [GitHub Releases](https://github.com/Ray-lea/Argus/releases/latest) or the [official download page](https://argustask.com/download/).

[**argustask.com**](https://argustask.com/) is the only official website. There are no other official domains, and Argus does not cooperate with third-party distribution websites.

For differences between the installer and portable editions, download verification, and update instructions, see [Installation and Updates](docs/start/install.md).

## 🔒 Privacy Policy

Argus processes process, hardware, network connection, and resource usage data locally on your computer. Settings, historical records, and diagnostic logs are stored locally.

Argus does not include usage telemetry, advertising tracking, or automatic crash reporting.

For details about data handling involving automatic updates, driver downloads, external services, and feedback, see the [Privacy Policy](PRIVACY.md#english).

## 💻 System Requirements

- **Operating System:** Windows 10 22H2 (Build 19045) or later, including Windows 11. Supports x64 and ARM64 architectures.
- **Graphics:** A graphics device and driver supporting DirectX 11.

See [Hardware Data and Compatibility](docs/guide/hardware-data.md#system-compatibility) for verified Windows versions, feature differences, and permission requirements.

## 🔑 Keyboard Shortcuts

| Action | Shortcut |
| --- | --- |
| Switch pages | `Ctrl` + `1` … `Ctrl` + `9` |
| Next / Previous page | `Ctrl` + `Tab` / `Ctrl` + `Shift` + `Tab` |
| Search | `Ctrl` + `F` or `/` |
| Run a new task | `Ctrl` + `N` (not available while typing in a text field) |
| Temporarily pause refreshing | Hold `Ctrl`; release to resume (Processes and Performance pages) |
| Open details | `Enter` |
| Terminate process | `Alt` + `E` or `Delete` (`Shift` + `Delete` skips confirmation) |
| Show or hide window globally | `Ctrl` + `Alt` + `Esc` |

For the complete shortcut list, open **Settings → Keyboard Shortcuts → View Shortcuts**. For more operational details, see the [User Guide](docs/guide/README.md).

## 📚 Documentation

In addition to the documentation included in the repository, you can browse the [online documentation](https://argustask.com/docs/), which covers both stable and development versions.

| Document | Overview |
| --- | --- |
| [Getting Started](docs/start/quick-start.md) | Quick start, Argus overview, installation and updates, comparison with Windows Task Manager |
| [User Guide](docs/guide/README.md) | Interface and controls, background operation and shortcuts, settings, hardware data sources and limitations |
| [Development Guide](docs/development/README.md) | Development environment and commands, build and cache mechanisms, performance baselines and measurement methods |
| [Architecture](docs/architecture/README.md) | System layers and data flow, technology choices, module responsibilities |
| [Design](docs/design/README.md) | Design principles, chart animation implementation, window appearance and materials |
| [Not Planned](docs/not-planned.md) | Requests that have been evaluated and excluded from the roadmap |
| [Known Issues](docs/known-issues.md) | Current known limitations |
| [Changelog](changelog/en.md) | Detailed changes across releases |

## 💬 Community and Feedback

- [GitHub Discussions](https://github.com/Ray-lea/Argus/discussions)
- [Official Discord Server](https://discord.gg/DUJzvrTNDq)
- [QQ Group 1102367945](https://qm.qq.com/q/vDZcqepGZU)
- [Telegram Channel @argustask](https://t.me/argustask)

For usage questions, visit [GitHub Discussions — Q&A](https://github.com/Ray-lea/Argus/discussions/categories/q-a).

You are also welcome to join the official Discord server or QQ group to report issues, suggest improvements, and share your experience. Join the Telegram channel for release announcements and project updates.

These links are also available from the application's **About** page.

## 🔧 Building from Source

Before building, prepare the following environment:

- Rust `stable-x86_64-pc-windows-msvc` or `stable-aarch64-pc-windows-msvc` toolchain (version 1.100.0 or later)
- Node.js 26.15.0 or later in the 26.x series (or 24.24.0 or later in the 24.x LTS series), and pnpm 12.30.1
- Visual Studio Build Tools with the **Desktop development with C++** workload installed

From the repository root, run the following commands in PowerShell:

```powershell
.\start.bat           # Development mode: automatically rebuilds and restarts after Rust or resource changes; keeps the current instance if compilation fails
.\start.bat build     # Release build: generates target\release\argus.exe
```

For additional commands covering code checks, installer packaging, and cache cleanup, see the [Development Guide](docs/development/README.md).

## 🤝 Contributing

Contributions through issues and pull requests are welcome.

Before contributing, please read the [Contributing Guide](.github/CONTRIBUTING.md).

Report security vulnerabilities privately according to the [Security Policy](.github/SECURITY.md).

## 🧭 Roadmap

Released changes are listed in the [Changelog](changelog/en.md). Future plans are available in the [Roadmap](docs/roadmap.md), and excluded requests are documented in [Not Planned](docs/not-planned.md).

Current work includes:

- [ ] **Expanded Hardware Sensor Support:** Continue expanding consumer hardware sensor coverage using the official PawnIO driver. See [Supported Hardware](docs/guide/hardware-support/supported.md) for current support.
- [ ] **Expanded Keyboard Shortcuts:** Distinguish left and right modifier keys and support combinations consisting only of modifier keys or two regular keys.

## 🙏 Acknowledgements

Argus is built on the following open-source projects:

| Project | Purpose |
| --- | --- |
| [GPUI Kit](https://gpui-kit.com/) | Native desktop components, windows, tables, and charts |
| [windows-rs](https://github.com/microsoft/windows-rs) | Rust bindings for native Windows APIs |
| [Biome](https://biomejs.dev/), [NSIS](https://nsis.sourceforge.io/) | Development checks and Windows packaging |
| [serde](https://serde.rs/), [reqwest](https://github.com/seanmonstar/reqwest), and other Rust crates | Serialization, network requests, and other foundational functionality |
| [PawnIO](https://pawnio.eu/), [PawnIO.Modules](https://github.com/namazso/PawnIO.Modules) | Signed driver and collection modules for optional kernel sensors |
| [ZenStates-Core](https://github.com/irusanov/ZenStates-Core), [LibreHardwareMonitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor), [GNR-SMU](https://github.com/Kyworn/gnr-smu) | References for CPU register layouts, including AMD SMU tables |
| [Intel IGCL](https://github.com/intel/drivers.gpu.control-library), [AMD ADL](https://github.com/GPUOpen-LibrariesAndSDKs/display-library) | GPU telemetry interfaces |

See [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) for the complete list of third-party components and their license notices.

Thanks to the [LINUX DO](https://linux.do/) community for its support.

## ⭐ Star History and Recognition

If Argus is useful in your daily workflow, consider giving the project a Star on GitHub. It is one of the most direct ways to support the project and help others discover it.

<a href="https://www.star-history.com/#Ray-lea/Argus&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Ray-lea/Argus&type=Date&theme=dark">
    <img src="https://api.star-history.com/svg?repos=Ray-lea/Argus&type=Date" alt="Argus Star History">
  </picture>
</a>

Argus has been selected for the [GPUI Kit official featured apps](https://gpui-kit.com/zh-CN/apps/) and was featured in Issue 422 of [Ruanyifeng's Technology Enthusiasts Weekly](https://www.ruanyifeng.com/blog/2026/12/weekly-issue-422.html).

## 📄 License

Argus is free software released under version 3 of the [GNU Affero General Public License](LICENSE), or any later version (`AGPL-3.0-or-later`).

<div align="center">
  <sub>Argus · Windows Task Manager · © 2026 Argus contributors</sub>
</div>
