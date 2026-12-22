# SheprdPK changelog

Local fork versions; upstream release notes are generated separately.

## [2026.12.21] - 2026-12-22

### Changed

- Synced `pk/app` onto official stable `v20261220.350` (200 commits since `07ffd544`, the only stable release in the range): upstream's fixes and features up to 20 December (Luau API named `sheprd.*` with `herdr` aliases kept, sidebar row drag order, Settled Stream redesign, release notes when clicking the version, scrollbar width and grab-area settings, etc.) while keeping every PK feature (Spaces groups/Today/search/status filters and FR translations, Details pane and icon, PK status bar, PK creator profile, compact sidebar buttons).
- Kept the PK compact icon button for the sidebar's New action instead of upstream's `New ▾` text button and space-picker chevron.
- Caught `docs/pk/CHANGELOG.md` up with 2026.12.16–2026.12.20: the status bar, About and update panel now show the build's real version (`PK 2026.12.21`) instead of staying on `PK 2026.12.15`.

## [2026.12.20] - 2026-12-19

### Added

- French appears in **Settings > Language** (`Système (Français)` and `Français`): `locales/fr` catalogue with the language name and the main Settings and General page labels, on top of the Spaces translation.

## [2026.12.19] - 2026-12-19

### Added

- French translation of Spaces through `ui.t` and the `moonframe/app/locales/{en-US,fr}/worktrees.ftl` catalogues: titles, filters, search, groups, leads, pins and tooltips show in French when the system language is French, with English as fallback.

## [2026.12.18] - 2026-12-19

### Added

- Each Spaces group accepts several leads: clicking a session's star adds it to the group's leads (at the top, `lead` badge) without removing the others, and clicking a full star removes it; old single leads are read back automatically.

## [2026.12.17] - 2026-12-19

### Changed

- Performance optimisations without removing features: Moonframe state is rebuilt only when it changes, background polls are spaced out (load 5 s, ports 10 s, Details 10 s/30 s, Git 10 s/60 s, Material icons 30 s, PK providers 10 s/60 s), animations are capped at 20 fps and the terminal image cache at 128 MB.

## [2026.12.16] - 2026-12-19

### Added

- Each Spaces group's pin button keeps the project visible in the Today filter even when none of its sessions was started today; the state is remembered between launches and does not bypass the status filters.

## [2026.12.15] - 2026-12-17

### Changed

- Synced `pk/app` onto upstream main `07ffd544` (302 commits, including official releases `v20261215.266` and `v20261216.286`): latest upstream fixes and features while keeping the PK build (Spaces groups/Today/search/status filters, Details pane and icon, project size pill, commit graph and GitHub link, PK status bar, PK theme/creator profile, isolated PK profile/state/socket/files).
- Kept the PK Spaces sidebar mod across upstream's worktrees header rewrite, preserving the PK interface and its filters.

### Fixed

- The project icon at the foot of Details follows a changed `icon.png`: the `gitcounts` provider copies it under a content-versioned cache name, so the app draws the new icon instead of its cached old path.

## [2026.12.14] - 2026-12-17

### Fixed

- The project icon at the foot of Details follows a changed `icon.png`: the `gitcounts` provider copies it under a content-versioned cache name, so the app draws the new icon instead of its cached old path.

## [2026.12.13] - 2026-12-15

### Fixed

- The previous/next workspace shortcuts (Cmd+Opt+Up/Down) now stay inside the Spaces Today filter: while Today is shown, they step only through today's projects instead of focusing another one and stamping it as used today. A search query still looks through every session, so the scope follows the list.

## [2026.12.12] - 2026-12-15

### Changed

- Synced `pk/app` onto upstream main `537f85ba8` (1,821 commits, including official stable `20261211.129` and the beta line up to `20261214.249`): all upstream fixes and features are in the PK build (CI on the default branch in Details, new Moonframe layouts, announce/review/remote-signing features, etc.).
- Upstream's pane directional moves (`#1816`), per-side Details split state (`#2066`), Material icons provider (now native Rust, no `material.py`), Browser store refactor and new About layout are merged with the PK adjustments.

### Fixed

- Every PK feature is kept across the sync: Spaces groups/Today/search/status filters and the PK status bar chips, Details icon at the foot, Sessions tab, project size pill, commit graph and GitHub link, resizable Details (240–640 px) with fixed titlebar toggle, PK theme/creator profile, isolated PK profile/state/socket/files, Cmd-click rendered HTML, Edge Light probe, keep-awake on launch, and the separate PK version click.
- The local Moonframe profile no longer overrides the `material` provider with `material.py`; the app's native provider reads `~/.config/sheprd-moonframe/material` directly.

## [2026.12.11] - 2026-12-11

### Fixed

- Clicking the official version at the bar's right edge says whether it is up to date, or names the newer release, instead of opening the GitHub release page.

### Added

- Searching Spaces looks through every session, not only those the active Today or status filters kept, so a project outside Today can be found and opened; clearing the search restores the filter.

## [2026.12.10] - 2026-12-11

### Fixed

- The Details pane loads its commit graph again: the toolkit `commit-graph` component was missing after the Moonframe sync, so the Files/Git/Sessions pane failed to mount. A copy now ships in the app's components and resolves locally.

## [2026.12.09] - 2026-12-10

### Added

- The Details pane shows the focused project's `icon.png` at its foot. The gitcounts provider already copies the checkout's icon (or the repository/main worktree's when a linked worktree has none) into the image cache; the pane now draws it, letterboxed on the sidebar colour.

## [2026.12.08] - 2026-12-09

### Added

- A cmd-click on a printed HTML page (`report.html`) opens it rendered in the system's browser instead of showing code in the editor; URLs already opened.

## [2026.12.07] - 2026-12-08

### Changed

- Synced `pk/app` onto upstream main `580b8278c` (211 commits): December 8 release fixes, richer Details, Git icons, sharing, cloud and hardening, keeping every PK mod (Details/Sessions, project size, graph, GitHub link, Spaces, Today, `used_today`, theme, groups, panes and status bar).

### Fixed

- The Details merge keeps the Sessions tab, GitHub link, commit graph and size pill while taking upstream's Git icons, colours and status badges; the Git split stays mounted across tabs.

## [2026.12.06] - 2026-12-08

### Fixed

- The **Details** pane (Files, Git, Sessions) resizes from its inner edge like the sidebar: its width stays between 240 and 640 px, it keeps the chosen size when the window changes, and each position (left or right) has its own divider and keeps its width instead of being locked at 300 px.

## [2026.12.05] - 2026-12-08

### Changed

- Synced `pk/app` onto upstream main `b3dffdd83` (82 commits): cloud deploy, demo, teleport, mobile and security hardening, with every PK mod kept (status bar, Details, Spaces, Today, `used_today`, theme, project groups and panes).

## [2026.12.04] - 2026-12-07

### Changed

- The bundle's `herdr-core` companion is reinstalled from the fork's pinned version (0.1.22) on every update instead of staying at 0.1.13.

### Fixed

- Moving a pane right, left, up or down works again: Herdr refuses a move within one tab, so each direction trades places with its immediate neighbour and only appears when that neighbour exists.

## [2026.12.03] - 2026-12-07

### Changed

- Sync `pk/app` onto upstream main `3689ee169` (594 commits) while keeping every PK profile and mod: Details, Spaces filters, Today, `used_today`, PK/official versions, theme, project groups and movable panes. Upstream fixes to Details, the sidebar, the status bar and releases are included.

### Fixed

- The PK chip shows the whole CalVer `2026.12.03`, never `26.12.3`; the official app is updated to `20261205.1`, which the right-hand chip now reports.

## [2026.12.02] - 2026-12-07

### Changed

- The status bar separates the two applications: the PK chip keeps the fork's version (2026.12.02), and the number on the right shows the installed official Sheprd version and the latest known release (20261201.1 → 20261205.1) when an update exists. Clicking opens the official releases.

## [2026.12.01] - 2026-12-07

### Added

- A **Today** button in the Spaces bar shows the sessions used today in one click, whatever their status.

### Fixed

- The status bar and About show the real PK version (2026.12.01) instead of "dev"; the PK version chip stays visible.

### Changed

- Corrected December CalVer: releases since 3 December were still labelled 2026.11; the series restarts at 2026.12.01.

## [2026.11.67] - 2026-12-07

### Added

- Spaces records the workspace brought to the front during the day in `workspace-usage.json`, across app restarts; the Today filter now includes sessions used without an agent status change.

## [2026.11.66] - 2026-12-07

### Changed

- Spaces filters separate statuses from recent work: "Today · any status" shows sessions worked today whatever their state, picking a state clears Today, opening the panel no longer restores an old selection, and a group's dot follows the sessions shown.

### Fixed

- A filter no longer keeps the focused session when it does not match.

## [2026.11.65] - 2026-12-06

### Fixed

- Keep the History divider's height across tab and session changes: the Git split stays mounted while another Details tab or checkout is shown, instead of being rebuilt at its initial size.

## [2026.11.64] - 2026-12-05

### Fixed

- History draws Moonframe's lane graph again: remove the local `commit-graph` override that colored every commit by row instead of keeping one stable color per branch.

## [2026.11.63] - 2026-12-04

### Fixed

- Details opens on the folder of the session that triggered it when the session has no registered local folder, instead of showing no checkout.

## [2026.11.62] - 2026-12-04

### Changed

- Sync the fork with upstream main (450 commits), including dormant sessions dimming in Spaces (#1869), the PK theme (#1870), and the upstream window, iOS and remote fixes.
- Merge the stock Details pane's shared-checkout notice into the PK Details pane and ship the commit-graph component it draws.
- Hide the PK version chip when the usage footer shows numbers or the window is narrow, so the status bar keeps its controls in view.

## [2026.11.61] - 2026-12-03

### Fixed

- Give Spaces session names more room by removing the redundant spacer, moving the lead badge to the group header and exposing the full name on hover.

## [2026.11.60] - 2026-12-03

### Fixed

- Keep the Details toggle at the window's right edge when the pane is on the right, left, or hidden.

## [2026.11.59] - 2026-12-03

### Fixed

- Restore previous returns to the pre-profile settings: a second Apply no longer replaces the snapshot, and the snapshot is removed only after a successful restore.

## [2026.11.58] - 2026-12-03

### Fixed

- Applying the PK profile opens Details immediately; Restore previous restores the changed settings and the previous Details position.

## [2026.11.57] - 2026-12-03

### Added

- Add an experimental PK creator profile action in Labs that saves the PK appearance and enables the Moonframe Spaces and Details window on the next launch.

## [2026.11.56] - 2026-12-03

### Added

- Add the bundled **PK** theme (MonoCode dark palette: #171717, #ebebeb ink, #4da3f5 accent), selectable in Settings > Theme. The rest of the PK look: compact-rounded layout, Orca status icons, 11 pt text.

## [2026.11.55] - 2026-12-03

### Fixed

- Put the "lead" badge back at the end of the row, before the star, so it no longer truncates the session name. The lead's star is filled and accented.

## [2026.11.54] - 2026-12-03

### Changed

- Drop the textual "lead" badge so session names are no longer truncated; the pinned row and its accent star say enough.
- Give devices real headers: a band with a laptop/server icon, the name and a count, separated from the next section.
- Use a calendar for "Work today"; the star is reserved for the lead.

## [2026.11.53] - 2026-12-03

### Fixed

- Restore the last filter combination with the toolbar button; initially suggest Working + Blocked, then suspend and restore the selection without forgetting it.
- Exercise actual filter actions: Work today works, Orca filter chips share one row with labelled tooltips, and a pinned lead cannot bypass today's filter.
- Keep host sections, remote paths and `/` roots in Spaces; identical paths on different devices have independent folds and leads.
- Include Working/Blocked workspaces in Work today without a separate agent record. Today's history still covers only activity observed by the app.

## [2026.11.52] - 2026-12-02

### Fixed

- Remember the last filter selection: one click on the button defilters, the next restores the previous selection.
- Wire the "Work today" filter (clicking did nothing) and show every filter on a single row of icon chips with tooltips.
- Group sessions per device in the All-devices view (a header per device); a remote session groups by its own folder's parent instead of "Sans dossier".

## [2026.11.51] - 2026-12-02

### Fixed

- Mark the active tab (Files / Git / Sessions) in the Details pane.
- Generic folder icon for folders without a themed icon (no more concentric circles).
- Line counts in green/red in Files and Git; in Spaces, show "+414 −151" once (values arrive pre-signed) and colour additions and deletions.

## [2026.11.50] - 2026-12-02

### Fixed

- Apply the per-folder colour to Spaces group headers: coloured folder icon and name, lightly tinted background — the hue existed but was never wired to the header.

## [2026.11.49] - 2026-12-02

### Added

- Dim dormant Spaces sessions: no commit or activity for seven days, unless focused or with a busy agent.
- Give each Spaces group header a stable colour per folder.
- Colour the project-size pill against configurable bands (gray/green/yellow/orange/red, 100/500/1000/2000 MB by default).

## [2026.11.48] - 2026-12-02

### Added

- Show the project size as a pill beside the name in the Details pane, measured in the background and cached for two minutes.

## [2026.11.47] - 2026-12-02

### Added

- A cumulative "Work today" Spaces filter: sessions with work since local midnight (seen activity or a busy agent), with a count.

## [2026.11.46] - 2026-12-02

### Changed

- Compact the Spaces column: 20 px group headers, tighter session rows with the branch shown only on the focused session, smaller toolbar and filter chips.

## [2026.11.45] - 2026-12-02

### Fixed

- Keep the clicked session visible with its group while a filter is active, even when focusing settles its status; the open session is preserved and the rest stay filtered.

## [2026.11.44] - 2026-12-02

### Added

- Group Spaces sessions automatically by parent folder.
- Pin any session as its group's **lead**: it heads the group with a lead badge and counts in the group status.
- Draw Git tags as coloured pills in Git → History.
- Replace the Agents tab with **Sessions**: the folder's recorded sessions and dates, including local OpenCode metadata.

### Changed

- State filters hide groups without a matching session, with a "N groups hidden — Show all" footer.
- A/B/C Spaces prototypes live in `patch/mockups/spaces/`; variant C is the chosen direction.

### Fixed

- Filters no longer leave empty groups visible; sessions without a folder stay in a "Sans dossier" group.

## [2026.11.43] - 2026-12-02

### Fixed

- Restore History's GitHub button using the selected repository's `origin` remote, including when there are no commits.
- Preserve the full Git header (repository, Reveal and branch) above the Changes/History sections.

## [2026.11.42] - 2026-12-02

### Fixed

- Keep all Spaces rows in the scroll area: a non-final `table.unpack` retained only the first device or group header while the counter remained correct.
- Assert that all 46 local session labels and a remote session are present in the rendered tree, including grouped and ungrouped rows.

## [2026.11.41] - 2026-12-02

### Changed

- Draw a compact rail when the sidebar is collapsed: each workspace's project tile with its agent state, and a button to expand the sidebar again.

## [2026.11.40] - 2026-12-02

### Changed

- Show project groups inline with Spaces sessions; creating a group no longer switches to a separate view.
- Put New Session, New Group, the command menu, search, collapse and cumulative state filters on one toolbar, with icon-only creation controls.
- Filter the same workspace rows so their rotating status indicators and change badges remain visible.

## [2026.11.39] - 2026-12-02

### Changed

- Show project groups inline with sessions, using the same workspace rows and their native status indicators.
- Put New Session, New Group, the command menu, search, collapse and cumulative agent-state filters in one toolbar; Filter clears all selected states when clicked again.

### Fixed

- Replace unavailable Moonframe icons on New Group and Collapse with valid glyphs; the old warning marker also prevented New Group clicks.

## [2026.11.38] - 2026-12-02

### Changed

- Make agent-state filters cumulative on the native Spaces list, preserving its original rows and indicators; clicking Filter again clears all selected states.

## [2026.11.37] - 2026-12-02

### Changed

- Use icon-only toolbar controls for New Session (+) and New Group (folder plus).

## [2026.11.36] - 2026-12-02

### Fixed

- Draw the empty state of an agent-state filter as text again: `ui.text` takes no `padding`, so the "No … spaces" message rendered as a warning marker. Padded row added, with regression tests over the worktrees mod's filtered views.

## [2026.11.35] - 2026-12-02

### Changed

- Keep the native Spaces workspace list as the default; Spaces and Groups remain accessible from one toolbar.
- Put New Session, New Group, and status filters in the Spaces toolbar. All restores the complete native list.

### Fixed

- Do not hide workspaces on mod startup; apply an agent-state filter only after the user selects one.

## [2026.11.34] - 2026-12-01

### Added

- Bring Spaces and Groups together with search, new-session and new-group actions, and global folding.
- Filter by each agent state, matching both workspace summaries and agents assigned to a workspace.

### Changed

- Keep Details in a fixed upper-right titlebar slot; its icon shows hidden, right and left pane states.

### Fixed

- Replace the active-only Spaces filter with direct filtering for every agent state.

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
