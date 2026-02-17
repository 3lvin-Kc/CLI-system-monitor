# NeonDash - A Beautiful Rust CLI Dashboard

## Project Overview
- **Project Name**: NeonDash
- **Type**: Terminal User Interface (TUI) Dashboard
- **Core Functionality**: Real-time system monitoring dashboard with cyberpunk/neon aesthetics
- **Target Users**: Developers and sysadmins who want a visually stunning system monitor

## UI/UX Specification

### Layout Structure
- **Main Layout**: Grid-based dashboard with 4 main panels
  - Top: Header bar with title and current time
  - Left: System info panel (OS, hostname, uptime)
  - Center: CPU/Memory usage with animated bars
  - Right: Network status and disk usage
  - Bottom: Footer with keyboard shortcuts

### Visual Design

#### Color Palette
- **Background**: #0d0d0d (near black)
- **Primary**: #00ffff (cyan)
- **Secondary**: #ff00ff (magenta)
- **Accent**: #ffff00 (yellow)
- **Success**: #00ff00 (green)
- **Warning**: #ffaa00 (orange)
- **Error**: #ff0044 (red)
- **Text Primary**: #ffffff (white)
- **Text Secondary**: #888888 (gray)
- **Panel Background**: #1a1a2e (dark blue-gray)
- **Border**: #2d2d44 (muted purple-gray)

#### Typography
- **Font**: Monospace (terminal default)
- **Title**: Bold, 18px equivalent
- **Headers**: Bold, 14px equivalent
- **Body**: Regular, 12px equivalent
- **Small/Labels**: 10px equivalent

#### Spacing
- Panel padding: 1 unit
- Panel margins: 1 unit
- Widget spacing: 0.5 units

#### Visual Effects
- Glowing borders (simulated with bright colors)
- Animated progress bars with gradient-like color transitions
- Pulse animation on active elements
- Smooth transitions between states

### Components

1. **Header Bar**
   - Title "◈ NEONDASH ◈" with cyan glow
   - Real-time clock display (HH:MM:SS)
   - Animated border

2. **System Info Panel**
   - OS name and version
   - Hostname
   - System uptime
   - Kernel version

3. **CPU Monitor**
   - Overall CPU usage percentage
   - Per-core usage (if available)
   - Animated bar graph

4. **Memory Monitor**
   - Used/Total RAM
   - Usage percentage
   - Visual bar with color gradient

5. **Disk Usage Panel**
   - Mount point
   - Used/Total space
   - Usage bar

6. **Network Panel**
   - Interface name
   - IP address (if available)
   - Connection status indicator

7. **Footer Bar**
   - Keyboard shortcut hints
   - Status messages

### Interactive Behaviors
- **Tab/Arrow keys**: Navigate between panels
- **q**: Quit application
- **r**: Refresh data manually
- **h**: Toggle help overlay
- Smooth cursor movement between widgets

## Functionality Specification

### Core Features
1. Real-time system information gathering
2. Auto-refresh every 2 seconds
3. Keyboard navigation between panels
4. Responsive layout (adjusts to terminal size)
5. Graceful error handling for missing data

### User Interactions
- Keyboard-only navigation
- Visual feedback on focus
- Error states displayed gracefully

### Data Handling
- Use `sysinfo` crate for system metrics
- Parse /proc on Linux or Windows APIs
- Cache values briefly to prevent flickering

### Edge Cases
- Terminal too small: Show minimum viable layout
- Missing permissions: Display "N/A" for restricted data
- Network disconnected: Show "No Connection"

## Acceptance Criteria
1. Application launches without errors
2. All 4 main panels render correctly
3. Data refreshes every 2 seconds
4. Keyboard navigation works (Tab, arrows, q to quit)
5. Colors match the specified palette
6. Animations are smooth (60fps target)
7. No panics or crashes during operation
8. Builds successfully to standalone binary

## Technical Stack
- **Language**: Rust
- **TUI Framework**: ratatui (formerly tui-rs)
- **Terminal**: crossterm (cross-platform)
- **System Info**: sysinfo
- **Async**: tokio (for async operations if needed)
- **Logging**: tracing

