# Tasks

## High Priority
- [x] **Backend Integration:** Update HyDE, Whisker, and Ambxst configurations to import generated UHS theme artifacts.
- [x] **Conflict Resolution:** Implement guards for Hyprland configuration sources (Fixed via `noerror` wrappers and defensive generation).
- [x] **Notification Suppression:** Prevent visual bleed from underlying HyDE scripts (Fixed via script patches).
- [x] **Process Orchestration:** Ensure clean stack transitions (Fixed by making `stop_other_stacks` default and adding regex detection).
- [x] **Ambxst Full Setup:** Resolved process conflicts, invalid config paths, and missing dependencies (`axctl`, fonts).
- [x] **Source Rewriting (Sanitizer):** Implemented automated regex-based configuration patching to handle breaking syntax changes and source linking.

## Medium Priority
- [x] **Improved Diagnostics:** Enhance the `doctor` command to provide more actionable advice.
- [ ] **Sanitizer Expansion:** Add more rules to the `Sanitizer` class for other common configuration inconsistencies.
- [ ] **Robust Crash Recovery:** Implement a mechanism to detect and automatically restart failed shell backends.
- [ ] **Validation Logic:** Add JSON schema validation for backend and theme manifests.
- [ ] **User Documentation:** Create a guide for adding new backends and custom themes.

## Low Priority
- [ ] **GUI Wrapper:** Develop a simple tray icon or menu for switching themes/backends visually.
- [ ] **Plugin System:** Allow for custom artifact exporters beyond the built-in formats.
