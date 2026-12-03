# Try the PK creator profile

This experimental branch includes the PK fork's Moonframe Spaces and Details
implementation as well as the bundled PK palette. It is a test branch, not a
merge-ready change against upstream main.

1. Check out `mondary/sheprd` branch `pr/pk-creator-profile`.
2. Build Sheprd with its `moonframe` Cargo feature. For local Moonframe
   development, follow `docs/moonframe.md` and use `just run-moonframe`.
3. Open **Settings > Labs > Creator profiles** and choose **Apply PK**.
4. Restart Sheprd to enter the Moonframe window using the saved settings.

The action applies the PK colours, compact-rounded layout, Orca status icons,
11-point text and presentation settings, and enables the Moonframe window and
tools. It keeps unrelated preferences, devices, credentials, sessions and the
user's keep-awake choice. The bundled PK interface supplies the Spaces and
Details layout; per-folder icons from Material Icon Theme are optional local
assets, so missing themed icons use fallbacks.

This is a prototype: its full fork history and upstream compatibility need to
be reviewed, and a one-click restore of previous presentation settings is not
yet implemented. Check and back up your own settings before testing it.
