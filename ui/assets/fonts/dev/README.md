# Dev fonts

Extra faces the DevTool theme editor offers in debug builds (`ui/src/fonts.rs`, `available_faces`).
Nothing here is compiled into the binary; a theme that uses one names it by path. A face that ends
up in the shipped theme must first be bundled in `ui/assets/fonts/` like Inter.

| File | Source | Licence |
|---|---|---|
| `Inter-Light.ttf`, `Inter-SemiBold.ttf` | Inter 4.1, `Inter-4.1.zip`, `extras/ttf/` (same zip as the bundled Inter) | SIL OFL 1.1, `../OFL.txt` |
| `IBMPlexSans-Light.ttf`, `-Regular`, `-Medium`, `-SemiBold` | https://github.com/IBM/plex/releases/tag/%40ibm%2Fplex-sans%401.1.0, `ibm-plex-sans.zip`, `fonts/complete/ttf/` | SIL OFL 1.1, `IBMPlex-OFL.txt` |
| `IBMPlexMono-Regular.ttf`, `-Medium` | https://github.com/google/fonts/tree/main/ofl/ibmplexmono | SIL OFL 1.1, `IBMPlex-OFL.txt` (from `ofl/ibmplexsans/OFL.txt`) |

The editor also lists the system's font folders (`%WINDIR%\Fonts`, the per-user font folder, and the
usual Linux and macOS folders), so Segoe UI and other installed faces can be tried without copying.
