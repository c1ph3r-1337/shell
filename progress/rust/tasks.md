# Tasks (Rust Version)

## High Priority
- [x] **Workspace Initialization:** Setup Cargo workspace with `uhs-core`, `uhs-cli`, and `uhs-gui`.
- [x] **Core Logic:** Native process detection, manifest parsing, and orchestration.
- [x] **Configuration Sanitizer:** Ported regex rules for Hyprland v0.55+.
- [x] **CLI Implementation:** Fully functional command set with `clap`.
- [x] **Atomic SVG UI:** Reconstructed GUI from individual components for precise control.
- [x] **Dynamic Feedback:** Implemented zoom-out animations for interactive elements.
- [x] **Integrated Previews:** High-quality 320px rounded previews.
- [x] **Command Center Menu:** Functional ESC-controlled overlay with Revert/Credits.

## Medium Priority
- [x] **Warning Cleanup:** Achieved a zero-warning build state.
- [ ] **Validation Logic:** Add JSON schema validation for manifests.
- [ ] **Structured Logging:** Replace `println!` with the `tracing` crate.

## Low Priority
- [ ] **Animated Transitions:** Add cross-fade effects when switching previews.
- [ ] **Hot Reload:** Auto-refresh UI when JSON themes are edited.
