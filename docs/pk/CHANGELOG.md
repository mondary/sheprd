# SheprdPK changelog

Local fork versions; upstream release notes are generated separately.

## [2026.11.33] - 2026-12-01

### Added

- Draw the commit graph in the native Details history again, with structured commits from the provider.
- Split Changes and History into resizable panes.

### Fixed

- Give every Files row the same height and padding, so folders and files are spaced evenly.

## [2026.11.32] - 2026-12-01

### Fixed

- Use a valid padding value on the Details Reveal button: Moonframe accepts only named spacing there, and the table form made the whole button render as a warning marker.

## [2026.11.31] - 2026-12-01

### Fixed

- Use a supported icon and reserve room for Reveal in both Details headers; clamp Details to the same 300 px width on either side.

## [2026.11.30] - 2026-12-01

### Fixed

- Keep the Details pane at its 300 px width on either side of the main view; keep Reveal visible in the native Details headers.

## [2026.11.28] - 2026-12-01

### Fixed

- Remove unsupported Moonframe layout fields and icon names that rendered warning triangles in the Details history and New Group control.

## [2026.11.27] - 2026-12-01

### Fixed

- Keep Details change and commit rows to one readable line so large histories cannot overlap; shorten and darken the PK version badge.

## [2026.11.26] - 2026-12-01

### Changed

- Make the pane context-menu directions swap with the actual adjacent pane, including when the clicked pane is focused.

## [2026.11.25] - 2026-12-01

### Changed

- Use Material Icon Theme file and folder icons in the native Details panel when an icon pack is installed; keep generic icons as fallback. The PK profile no longer overrides native Details.
- Add Reveal in Finder controls to the native Files and Git tabs.

## [2026.11.24] - 2026-12-01

### Changed

- Keep the official Sheprd release version in its native updater chip and show the PK version in a separate yellow status item linking to upstream PRs.

## [2026.11.23] - 2026-12-01

### Added

- Show added and removed line counts next to each changed file in the native Details Files tab.

## [2026.11.22] - 2026-12-01

### Changed

- Clarify Spaces and Groups as separate views, show saved group members when their workspaces are closed, and create groups from the focused folder with matching open projects attached.

## [2026.11.21] - 2026-12-01

### Added

- Add pane context-menu moves to the right, left, up, or down relative to the other focused pane in the tab.

## [2026.11.20] - 2026-12-01

### Added

- Add a Settings option to turn Keep Awake on automatically when Sheprd launches.

## [2026.11.19] - 2026-12-01

### Fixed

- Restore the Material icons in the Files and Git tabs: the provider read the pack from the official app's config folder (removed by the PK separation); the pack's 175 PNGs now live in the `sheprd-moonframe` profile, which the provider reads.

## [2026.11.18] - 2026-12-01

### Fixed

- Use the native status bar on the upstream-main base: Details lives in the title bar, and the system load, GPU, Keep Awake cup and PK version/update controls work again.
- Show per-file added and removed lines (`+N` / `−M`) in the Files tab, as the Git tab already does.

## [2026.11.17] - 2026-11-30

### Fixed

- Restore the Details column on the upstream-main base: Moonframe tools and the Details pane are visible by default, the profile follows the shell's `local_folder`, and the multi-repository provider is back.

## [2026.11.16] - 2026-11-30

### Changed

- Rebase SheprdPK on upstream `main`: the sidebar groups, project retention, Details pane, Changed panel, Edge Lighting and Orca marks now come from upstream, which carries the merged fork work.
- Keep only the PK layer on top: the separate Moonframe profile, control socket, UI settings, browser tabs and window state, the About support link, and the PK version.

## [2026.11.15] - 2026-11-30

### Fixed

- The Details Files tab follows the focused workspace folder again: the files provider asks the running SheprdPK app for the focused workspace, instead of the official app or stale snapshots.
- The local Details profile copy is back in sync with the built-in pane, so its Reveal button on the Files tab is active.

## [2026.11.14] - 2026-11-30

### Added

- Reveal button on the Details Files tab, opening the browsed folder in Finder or the file manager without needing Git.

## [2026.11.13] - 2026-11-30

### Fixed

- Keep the Orca agent mark before grouped project names, as on every workspace row.

## [2026.11.12] - 2026-11-25

### Fixed

- Keep the legacy UI profile out of the official app and isolate SheprdPK preferences and tabs for side-by-side use.

## [2026.11.11] - 2026-11-25

### Fixed

- Give SheprdPK its own UI settings, browser tabs and window state, independent of the official app.

## [2026.11.10] - 2026-11-25

### Fixed

- Route SheprdPK's macOS launcher and CLI to their own control socket so launching PK does not bring up the official window.

## [2026.11.09] - 2026-11-25

### Changed

- Integrate upstream Sheprd `v20261123.1` while keeping the PK profiles, project groups, movable Details pane and native Moonframe indicators.

## [2026.11.08] - 2026-11-24

### Fixed

- Closing a project from its menu removes its row from Spaces, and a retained project row offers "Remove from list".

## [2026.11.07] - 2026-11-24

### Fixed

- `update-app.sh` reads the project changelog at the repository root after the umbrella grouping.

## [2026.11.06] - 2026-11-24

### Changed

- SheprdPK lives in one umbrella repository now: this fork is its `vendor/` submodule and the local profiles sit beside it as `patch/`.

## [2026.11.05] - 2026-11-24

### Added

- The Details button moves the column on each click: right of the tabs, hidden, then left between the workspaces and the tabs. The choice is kept.

### Fixed

- Give the native status metrics the bar's full height, so quotas, resources and the keep-awake cup show.

## [2026.11.04] - 2026-11-24

### Fixed

- Restore the Moonframe status bar after native metrics become available at startup.

## [2026.11.03] - 2026-11-24

### Fixed

- Show the read-only check for official releases in the App Updates panel instead of About.

## [2026.11.02] - 2026-11-24

### Added

- Browse the changes, branch, and history of each Git checkout in a local parent folder.
- Open About or check for updates from the status bar version menu.

### Fixed

- Share the classic status bar's provider usage, system resources and steaming keep-awake cup with Moonframe.
- Pass Tab and Shift-Tab to the focused terminal rather than navigating the window.
