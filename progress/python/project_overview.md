# Project Overview: Universal Hypr Shell (UHS)

> [!CAUTION]
> **DEPRECATED**: This Python implementation has been replaced by the Rust version located in `uhs-rs/`. Please refer to `progress/rust/` for current documentation.

Universal Hypr Shell is a local orchestration layer designed for switching entire Hyprland shell backends dynamically without requiring a logout.

## Core Purpose
The project addresses the challenge of managing multiple desktop environment "stacks" or shells (such as HyDE, Whisker, or Noctalia) within the same Hyprland session. It allows users to transition between different shell experiences while maintaining a shared theme state.

## Key Features
- **Dynamic Backend Switching:** Stop and start different shell processes on the fly. Now features automated cleanup of non-target stacks by default to prevent process overlap.
- **Unified Theme Pipeline:** A single theme definition exports to multiple formats (CSS, SCSS, QML, ENV, JSON), ensuring visual consistency across different backend technologies.
- **Hyprland Integration:** Automatically generates and manages Hyprland configuration snippets with built-in `noerror` guards to prevent conflicts with existing configurations.
- **State Management:** Tracks the active backend and theme to allow for easy restoration and status reporting.

## Target Backends
- **HyDE:** The HyDE stack driven by `hydectl`.
- **Whisker:** A Quickshell-based backend.
- **Noctalia:** A local shell implementation.
