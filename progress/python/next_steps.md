# Next Steps

1. **Robustness & Validation:**
   Add JSON schema validation for manifests to prevent future configuration errors (like the invalid paths found in Ambxst).

2. **Sanitizer Rule Expansion:**
   Continue identifying legacy or inconsistent Hyprland configuration patterns and add them to the `Sanitizer` ruleset in `uhs/app.py`.

3. **Stress Testing:**
   Rapidly cycle between backends (especially Ambxst and Noctalia) to verify that the regex-based process detection and HyDE stack cleanup work flawlessly in all scenarios.

4. **Crash Recovery:**
   Implement a monitoring service that restarts a shell backend if its process dies unexpectedly.
