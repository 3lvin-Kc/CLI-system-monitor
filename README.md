# NeonDash

A sleek, terminal-based system monitor with a dark neon aesthetic.

## What is this?

NeonDash is a system monitoring tool that runs in your terminal. It displays real-time information about your computer's performance in a beautiful, colorful dashboard.

## Features

- **System Info** - Computer name, OS version, uptime
- **CPU Monitor** - Overall usage and per-core breakdown
- **Memory** - RAM usage with used/free/total
- **Disk** - Storage space and read/write speeds
- **Network** - Download/upload totals and current speeds

## Screenshots

```
┌ SYSTEM ────────┐┌ CPU ──────────────┐┌ MEMORY ────────────┐
│ OS: Windows    ││ ████████████████  ││ ██████████████     │
│ Host: MYPC     ││ 65.4%           ││ 78.2%             │
│ Uptime: 3h 22m ││ Core 0: 72%     ││ Used: 6.2 GB      │
│ CPU: Intel i5  ││ Core 1: 58%     ││ Free: 1.7 GB      │
└─────────────────┘└───────────────────┘└───────────────────┘
```

## Controls

| Key | Action |
|-----|--------|
| Tab / Arrows | Navigate panels |
| R | Refresh data |
| H | Show help |
| Q | Quit |

## Installation

```bash
# Clone the repository
git clone https://github.com/yourusername/neon-dash.git
cd neon-dash

# Build and run
cargo run --release
```

## Requirements

- Rust (latest stable)
- Windows, macOS, or Linux

## License

MIT
