-- MonoCode's shape, over Sheprd's MonoCode palette (themes/monocode).
-- Colors come from the theme; this file is the geometry and the few
-- interactive fills the toolkit would otherwise keep at Moonframe's defaults.
return style {
	-- MonoCode's controls: 6px, cards 10px. The theme keeps its own colors.
	radius = 6,

	rules = {
		-- Rows, tabs and toolbar buttons.
		item = { radius = 6 },
		["item:hover"] = { background = "#ffffff0d" },
		["item:selected"] = { background = "#ffffff1a" },
		button = { radius = 6 },
		badge = { radius = 999 },

		-- Fields: a 10% edge over a 3% wash, no heavy box.
		input = {
			background = "#ffffff08",
			border = true,
			border_color = "#ffffff1a",
			radius = 6,
			padding = { 5, 8 },
		},
		["input:hover"] = { border_color = "#ffffff26" },
		["input:focus"] = { border_color = "#ffffff33" },
		["input-placeholder"] = { color = "#ebebeb59" },
		["input-selection"] = { background = "#4da3f559" },
		["input-caret"] = { background = "#4da3f5" },

		-- Floating surfaces: MonoCode's #1c1c1c, 10px, one soft shadow.
		popover = {
			background = "#1c1c1c",
			radius = 10,
			border = true,
			border_color = "#ffffff1a",
			shadow = "0 16 48 -8 #00000099",
		},
		tooltip = {
			background = "#1c1c1c",
			radius = 6,
			border = true,
			border_color = "#ffffff1a",
			shadow = "0 8 24 -6 #00000080",
		},

		-- Panels as cards, and the hairline MonoCode draws between surfaces.
		panel = { radius = 10, border = true, border_color = "#ffffff0b" },
		["panel-header"] = { border = "none" },
		divider = { background = "#ffffff0b" },
		["overlay-backdrop"] = { background = "#000000", opacity = 0.35 },

		-- The rows Sheprd's own shell draws.
		[".worktree-tile"] = { radius = 6 },
		[".worktree-tile:selected"] = { background = "#ffffff1a" },
		[".worktree-row:hover"] = { background = "#ffffff0d" },
		[".agent-row:hover"] = { background = "#ffffff0d" },
		[".activity-tile:hover"] = { background = "#ffffff0d" },
		[".sheprd-head-tool"] = { radius = 6 },
		[".status-item:hover"] = { background = "#ffffff0d" },
		[".sheprd-link:hover"] = { opacity = 0.75 },
		[".usage-segment:hover"] = { background = "#ffffff0d" },
		[".usage-refresh:hover"] = { background = "#ffffff0d" },

		-- Edges: the hairline and its grip in MonoCode's accent.
		[".sheprd-left-edge-line"] = { background = "#ffffff0b" },
		[".sheprd-left-edge:hover"] = { background = "#4da3f559" },
		-- The sparkles' button (the feedback mod's) as an activity tile.
		[".feedback-button"] = { width = 32, height = 32, padding = 0, radius = 8, size = "title" },
		-- The device footer and its sheet, as Sheprd's own answer the pointer.
		[".sheprd-device-picker:hover"] = { background = "secondary" },
		[".sheprd-device-settings:hover"] = { background = "secondary" },
		[".sheprd-device-line:hover"] = { background = "secondary" },
		[".sheprd-device-chip:hover"] = { background = "secondary" },
		[".sheprd-device-trash:hover"] = { background = "secondary" },
		[".sheprd-device-activity:hover"] = { border_color = "muted-foreground" },
		-- The left pane's edge: a hairline; the shell draws its handle.
		-- An edge's handle, as Sheprd's own (src/panel_resize/grip.rs): its
		-- accent pill, 3 across, growing and easing in over 180ms.
		[".sheprd-grip"] = { background = "#4da3f5", radius = 999, opacity = 0, transition = "fade 180ms ease-out" },
		[".sheprd-grip-x"] = { width = 0, height = 3 },
		[".sheprd-grip-y"] = { width = 3, height = 0 },
		[".sheprd-grip-x:near"] = { width = 20, opacity = 0.35 },
		[".sheprd-grip-x:held"] = { width = 28, opacity = 0.6 },
		[".sheprd-grip-x:dragged"] = { width = 44, opacity = 0.9 },
		[".sheprd-grip-y:near"] = { height = 20, opacity = 0.35 },
		[".sheprd-grip-y:held"] = { height = 28, opacity = 0.6 },
		[".sheprd-grip-y:dragged"] = { height = 44, opacity = 0.9 },
	},
}
