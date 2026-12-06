-- The right pane: the focused worktree and the agents in it. Open it from
-- Details in the title bar.
local commit_graph = use "commit-graph"

local MATERIAL_EXT = {
	adoc = "asciidoc.png", asm = "assembly.png", astro = "astro.png", bash = "console.png",
	c = "c.png", cc = "cpp.png", cjs = "javascript.png", cpp = "cpp.png", cs = "csharp.png",
	css = "css.png", csv = "table.png", cxx = "cpp.png", dart = "dart.png", diff = "diff.png",
	ex = "elixir.png", exs = "elixir.png", fish = "console.png", gif = "image.png", go = "go.png",
	gql = "graphql.png", graphql = "graphql.png", h = "h.png", hpp = "hpp.png", html = "html.png",
	java = "java.png", js = "javascript.png", json = "json.png", jsonc = "json.png", jsx = "react.png",
	kt = "kotlin.png", lua = "lua.png", luau = "luau.png", md = "markdown.png", mdx = "mdx.png",
	mjs = "javascript.png", mp3 = "audio.png", mp4 = "video.png", pdf = "pdf.png", php = "php.png",
	plist = "xml.png", png = "image.png", ps1 = "powershell.png", py = "python.png", rb = "ruby.png",
	rs = "rust.png", rst = "markdown.png", sass = "sass.png", scss = "sass.png", sh = "console.png",
	sql = "database.png", svelte = "svelte.png", svg = "svg.png", swift = "swift.png", toml = "toml.png",
	ts = "typescript.png", tsx = "react_ts.png", txt = "document.png", vue = "vue.png", wasm = "webassembly.png",
	xml = "xml.png", yaml = "yaml.png", yml = "yaml.png", zig = "zig.png", zip = "zip.png", zsh = "console.png",
}

local MATERIAL_FILES = {
	[".env"] = "tune.png", [".env.local"] = "tune.png", [".gitignore"] = "git.png",
	[".gitmodules"] = "git.png", ["agents.md"] = "agent.png", ["changelog.md"] = "changelog.png",
	["dockerfile"] = "docker.png", ["go.mod"] = "go-mod.png", ["go.sum"] = "go-mod.png",
	["license"] = "license.png", ["license.md"] = "license.png", ["makefile"] = "makefile.png",
	["package-lock.json"] = "nodejs.png", ["package.json"] = "nodejs.png", ["pnpm-lock.yaml"] = "pnpm.png",
	["pyproject.toml"] = "python-misc.png", ["readme"] = "readme.png", ["readme.md"] = "readme.png",
	["requirements.txt"] = "python-misc.png", ["tsconfig.json"] = "tsconfig.png", ["yarn.lock"] = "yarn.png",
}

-- One line per row, whether a folder, a file or a change, so the list keeps
-- the same rhythm from top to bottom.
local ROW = 22
local TAG_COLORS = { "#6366f1", "#0d9488", "#c026d3", "#d97706", "#2563eb", "#db2777" }

-- Preserve the existing graph and colour its ref labels as rounded pills.
local function history_graph(commits)
	local graph = commit_graph { commits = commits, compact = true, row_height = ROW }
	local function decorate(node)
		if type(node) ~= "table" then return end
		if node.class and string.find(node.class, "commit-graph-ref", 1, true) then
			local label = node.text or node[1] or ""
			local hash = 0
			for index = 1, #label do hash = (hash * 31 + string.byte(label, index)) % 65521 end
			local color = TAG_COLORS[(hash % #TAG_COLORS) + 1]
			node.style = { color = color, background = `{color}22`, radius = 999, padding = { x = 6, y = 1 } }
		end
		for _, child in ipairs(node) do decorate(child) end
	end
	decorate(graph)
	return graph
end

local function material_icon(path: string, material: any): string?
	if not material then return nil end
	local lower = string.lower(path)
	local base = string.match(lower, "([^/]+)$") or lower
	local icon = MATERIAL_FILES[base] or MATERIAL_EXT[string.match(base, "%.([^.]+)$") or ""]
	return if icon and material.icons[icon] then `{material.dir}/{icon}` else nil
end

local function material_folder(name: string?, open: boolean, material: any): string?
	local folders = material and material.folders
	if not folders then return nil end
	local index = if name then folders.names[string.lower(name)] else nil
	-- Only a folder the theme names gets its own icon; anything else falls
	-- back to the plain folder glyph the rest of the UI draws.
	local icons = if index then folders.styles[index] else nil
	local icon = icons and icons[if open then 2 else 1]
	return if icon then `{material.dir}/{icon}` else nil
end

local function material_image(src: string?)
	return if src then ui.image { src = src, fit = "contain", width = 16, height = 16 } else false
end

local function list_row()
	return ui.row {
		align = "center", gap = "small", height = ROW, shrink = false,
		style = { padding = { x = 8 } },
	}
end

local function choice(text, message, to, icon)
	local row = list_row()
	row.msg, row.to = message, to
	table.insert(row, material_image(icon) or ui.icon { "folder", size = "small" })
	table.insert(row, ui.text { text, truncate = true })
	return row
end

-- A tab of the pane's header: Files, Git or Sessions. The active one reads
-- as selected, so the pane says which of them it is showing.
local function tab_choice(text, tab, active, icon)
	local row = list_row()
	row.msg = { tab = tab }
	row.class = if active then "details-tab details-tab-active" else "details-tab"
	table.insert(row, ui.icon { icon, size = "small" })
	table.insert(row, ui.text { text, truncate = true })
	return row
end

local function reveal_button(scope, path)
	return ui.row {
		class = "details-reveal",
		align = "center", gap = "small", padding = "small", shrink = false,
		msg = { scope = scope, reveal = path }, to = "provider:sheprd_details",
		tooltip = "Reveal in Finder",
		ui.icon { "folder", size = "small" },
		ui.text { "Reveal", size = "small", tone = "muted" },
	}
end

local function section_head(title, count)
	return ui.row {
		align = "center", gap = "small", shrink = false,
		style = { padding = { x = 8, y = 4 } },
		ui.text { title, weight = "semibold" },
		if count then ui.text { tostring(count), size = "small", tone = "muted" } else false,
	}
end

-- The focused checkout's weight, as a pill beside the pane's title. It
-- appears once the background measurement answers; its colour follows the
-- [project_size] bands, in megabytes.
local SIZE_COLORS = { green = "#3fb950", yellow = "#d29922", orange = "#db6d28", red = "#f85149" }

local function size_color(megabytes, scale)
	scale = scale or {}
	if megabytes >= (scale.red or 2000) then return SIZE_COLORS.red end
	if megabytes >= (scale.orange or 1000) then return SIZE_COLORS.orange end
	if megabytes >= (scale.yellow or 500) then return SIZE_COLORS.yellow end
	if megabytes >= (scale.green or 100) then return SIZE_COLORS.green end
	return nil
end

local function size_pill(bytes, scale)
	if type(bytes) ~= "number" or bytes <= 0 then return false end
	local value, unit
	if bytes >= 1073741824 then
		value, unit = bytes / 1073741824, "GB"
	elseif bytes >= 1048576 then
		value, unit = bytes / 1048576, "MB"
	else
		value, unit = bytes / 1024, "KB"
	end
	local text = if value >= 100
		then string.format("%.0f %s", value, unit)
		else string.format("%.1f %s", value, unit)
	local color = size_color(bytes / 1048576, scale)
	local style = if color then { color = color, background = `{color}1f` } else {}
	return ui.text { text, class = "details-size", style = style }
end

local function changed_file(name, path, added, removed, material, theme)
	local row = list_row()
	table.insert(row, material_image(material_icon(path, material)) or ui.icon { "file", size = "small" })
	table.insert(row, ui.text { name, truncate = true })
	table.insert(row, ui.spacer())
	if added and added ~= "0" and added ~= "-" then
		table.insert(row, ui.text { `+{added}`, size = "small", style = { color = if theme then theme.added else nil } })
	end
	if removed and removed ~= "0" and removed ~= "-" then
		table.insert(row, ui.text { `-{removed}`, size = "small", style = { color = if theme then theme.removed else nil } })
	end
	return row
end

local function files_pane(data, material, theme)
	local rows = {}
	local provider = "provider:sheprd_details"
	table.insert(rows, ui.row {
		align = "center", gap = "small", shrink = false,
		style = { padding = { x = 8, y = 4 } },
		ui.row { grow = true, ui.text { if data.directory == "" then (data.scope or "Files") else data.directory, weight = "semibold", truncate = true } },
		reveal_button(data.scope, data.directory or ""),
	})
	if data.parent then
		table.insert(rows, choice("↑ Parent folder", { directory = data.parent, scope = data.scope }, provider, material_folder(nil, true, material)))
	end
	for _, file in data.files or {} do
		if file.dir then
			table.insert(rows, choice(file.name, { directory = file.relative, scope = data.scope }, provider, material_folder(file.name, false, material)))
		else
			table.insert(rows, changed_file(file.name, file.relative, file.added, file.removed, material, theme))
		end
	end
	if #rows <= 1 then table.insert(rows, ui.text { "No files to show", tone = "muted" }) end
	return ui.column { grow = true, gap = "none", scroll = true, table.unpack(rows) }
end

local function changes_pane(git, data, material, theme)
	local rows = {}
	table.insert(rows, section_head("Changes", if git.changes then #git.changes else nil))
	for _, change in git.changes or {} do
		local row = list_row()
		table.insert(row, material_image(material_icon(change.path, material)) or ui.icon { "file", size = "small" })
		table.insert(row, ui.text { change.status, size = "small" })
		table.insert(row, ui.row { grow = true, ui.text { change.path, size = "small", truncate = true } })
		if change.counts then
			table.insert(row, ui.text { `+{change.counts[1]}`, size = "small", style = { color = if theme then theme.added else nil } })
			table.insert(row, ui.text { `−{change.counts[2]}`, size = "small", style = { color = if theme then theme.removed else nil } })
		end
		table.insert(rows, row)
	end
	if not git.changes or #git.changes == 0 then
		table.insert(rows, ui.text { if git.changes then "Clean" else "Status unavailable", tone = "muted", style = { padding = { x = 8 } } })
	end
	return ui.column { grow = true, gap = "none", scroll = true, table.unpack(rows) }
end

local function history_pane(git)
	local commits = git.log or {}
	local header = section_head("History", #commits)
	table.insert(header, ui.spacer())
	if type(git.github) == "string" and git.github ~= "" then
		table.insert(header, ui.row {
			class = "details-github", align = "center", gap = "small", shrink = false,
			msg = git.github, to = "app:open", tooltip = "View on GitHub",
			ui.icon { name = "brand-github", size = "small" },
			ui.text { "GitHub", size = "small", tone = "muted" },
		})
	end
	if #commits == 0 then
		return ui.column {
			grow = true, gap = "none",
			header,
			ui.text { if git.log then "No commits" else "History unavailable", tone = "muted", style = { padding = { x = 8 } } },
		}
	end
	return ui.column {
		grow = true, gap = "none",
		header,
		ui.column {
			grow = true, scroll = true,
			history_graph(commits),
		},
	}
end

local function sessions_pane(focused, data)
	if not focused then return ui.text { "No worktree in focus", tone = "muted" } end
	local folder = focused.local_folder or focused.folder
	if not folder then return ui.text { "No local folder", tone = "muted" } end
	if not data or data.scope ~= folder or not data.sessions then
		return ui.text { "Loading sessions…", tone = "muted" }
	end
	local sessions = data.sessions
	local rows = { section_head("Sessions", #sessions.rows) }
	table.insert(rows, ui.row { padding = "small", ui.text { "Most recent activity first", size = "small", tone = "muted" } })
	for _, session in sessions.rows do
		table.insert(rows, ui.column {
			class = "details-session", shrink = false, gap = "small",
			style = { padding = { x = 8, y = 6 }, border = "bottom", border_color = "border" },
			tooltip = `{session.folder}\n{session.id}`,
			ui.row {
				align = "center", gap = "small",
				ui.icon { "terminal", size = "small" },
				ui.row { grow = true, ui.text { session.title or session.id, truncate = true, weight = "semibold" } },
			},
			ui.row {
				align = "center", gap = "small",
				ui.badge { session.agent },
				ui.spacer(),
				ui.text { session.date or "Date unavailable", size = "small", tone = "muted",
					tooltip = if session.created_date then `Created: {session.created_date}\nLast activity: {session.date or "—"}` else "Recorded session date" },
			},
		})
	end
	if #sessions.rows == 0 then
		table.insert(rows, ui.row { padding = "small", ui.text { "No recorded sessions in this folder", tone = "muted" } })
	end
	if sessions.total > #sessions.rows then
		table.insert(rows, ui.row { padding = "small", ui.text { "Showing the 100 most recent sessions", size = "small", tone = "muted" } })
	end
	for _, source in sessions.unavailable or {} do
		table.insert(rows, ui.row { padding = "small", ui.text { `{source}: session history unavailable`, size = "small", tone = "muted" } })
	end
	return ui.column { grow = true, scroll = true, gap = "none", ui.column { shrink = false, gap = "none", table.unpack(rows) } }
end

-- A workspace on a main checkout another one shares: not a linked worktree,
-- so both see the same files and branch. The way out is a worktree of its own.
local function shared_notice(focused)
	if not focused or not focused.shared_checkout then return false end
	local other = focused.shared_with or "another workspace"
	local text = if focused.shared_checkout == "contended"
		then `Agents work here and in {other} at once, in the same folder: their changes and commits can overwrite each other's.`
		else `This workspace works in the same folder as {other}: both see the same files, index, and branch.`
	return ui.column {
		gap = "small",
		ui.text { "Not a linked worktree", weight = "semibold", tone = if focused.shared_checkout == "contended" then "warning" else nil },
		ui.text { text, tone = "muted", wrap = true },
		ui.column { msg = { command = "new_worktree" }, to = "provider:sheprd", list_row(),
			ui.icon { "folder", size = "small" }, ui.text { "New worktree…", truncate = true } },
	}
end

-- The Files tab, once the focused checkout's files are known.
local function files_tab(focused, data, material, theme)
	if not focused then return ui.text { "No worktree in focus", tone = "muted" } end
	local folder = focused.local_folder or focused.folder
	if not folder then return ui.text { "No local checkout", tone = "muted" } end
	if not data or data.scope ~= folder then return ui.text { "Loading…", tone = "muted" } end
	return files_pane(data, material, theme)
end

-- The Git tab. Its split stays mounted while the tab is hidden or the next
-- checkout loads, so the divider keeps the height the user dragged instead
-- of falling back to the initial pane sizes.
local function git_pane(focused, data, material, theme, active)
	local folder = focused and (focused.local_folder or focused.folder) or nil
	local loaded = folder ~= nil and data ~= nil and data.scope == folder
	local git = if loaded then data.git else nil
	local rows = {}
	local provider = "provider:sheprd_details"
	if loaded and #data.repos > 1 then
		for _, repo in data.repos do
			table.insert(rows, choice(repo, { repository = repo, scope = data.scope }, provider, material_folder(nil, false, material)))
		end
	end
	if loaded and git then
		table.insert(rows, ui.row {
			align = "center", gap = "small", shrink = false,
			style = { padding = { x = 8, y = 4 } },
			ui.row { grow = true, ui.text { git.path, weight = "bold", truncate = true } },
			reveal_button(data.scope, git.path),
		})
		table.insert(rows, ui.text { git.branch or "Unknown branch", tone = "muted", style = { padding = { x = 8, y = 2 } } })
	else
		-- Hold the same header height while the next checkout loads, so the
		-- divider keeps its place instead of springing up for one frame.
		table.insert(rows, ui.row {
			align = "center", gap = "small", shrink = false,
			style = { padding = { x = 8, y = 4 } },
			ui.row { grow = true, ui.text { "", weight = "bold", truncate = true } },
		})
		table.insert(rows, ui.text { "", tone = "muted", style = { padding = { x = 8, y = 2 } } })
	end
	local changes, history = false, false
	if active then
		if not folder then
			changes = ui.text { "No local checkout", tone = "muted", style = { padding = { x = 8 } } }
			history = changes
		elseif not loaded then
			changes = ui.text { "Loading…", tone = "muted", style = { padding = { x = 8 } } }
			history = changes
		elseif not git then
			changes = ui.text { "No checkout found", tone = "muted", style = { padding = { x = 8 } } }
			history = changes
		else
			changes = changes_pane(git, data, material, theme)
			history = history_pane(git)
		end
	end
	return ui.column {
		grow = true, gap = "none",
		ui.column { shrink = false, gap = "none", table.unpack(rows) },
		ui.column {
			grow = true,
			ui.vsplit {
				id = "details-git-sections",
				divider = true,
				ui.pane { size = 220, min = 96, changes },
				ui.pane { size = 280, min = 120, history },
			},
		},
	}
end

return mod {
	subscribe = { "provider/sheprd_details", "provider/material" },
	init = function(previous)
		local state = previous or {}
		if state.tab == "agents" then state.tab = "sessions" end
		return state
	end,

	update = function(state, msg)
		if type(msg) == "table" and msg.tab then state.tab = msg.tab end
	end,

	view = function(state, app)
		local sheprd = app.sheprd or { workspaces = {}, agents = {} }
		local theme = app.sheprd_theme or {}
		local material = app.material
		local focused
		for _, workspace in sheprd.workspaces do
			if workspace.focused then
				focused = workspace
			end
		end
		local tab = state.tab or "git"
		return ui.column {
			class = "sheprd-right",
			grow = true,
			gap = "normal",
			padding = "normal",
			style = { background = theme.sidebar },
			ui.row {
				gap = "small", shrink = false,
				tab_choice("Files", "files", tab == "files", "folder"),
				tab_choice("Git", "git", tab == "git", "git-branch"),
				tab_choice("Sessions", "sessions", tab == "sessions", "terminal"),
			},
			ui.row {
				align = "center", gap = "small", shrink = false,
				ui.row { grow = true, ui.text { if focused then focused.label else "No worktree in focus", class = "details-title", size = "large", weight = "bold", truncate = true } },
				if focused then size_pill(focused.project_size, sheprd.project_size) else false,
			},
			shared_notice(focused),
			-- The Git split stays mounted behind Files and Sessions, and
			-- through a checkout's reload, so its divider keeps its size.
			-- The other tabs cover it with an opaque sheet: replacing it
			-- would make Moonframe forget where the divider was.
			ui.column {
				key = "details-content",
				grow = true, gap = "none",
				git_pane(focused, app.sheprd_details, material, theme, tab == "git"),
				if tab ~= "git" then
					ui.column {
						float = "fill",
						grow = true, gap = "none",
						-- Swallow presses on empty space, so the hidden Git
						-- divider underneath cannot be dragged by mistake.
						pointer = "details-tab-content",
						style = { background = theme.sidebar },
						if tab == "files" then files_tab(focused, app.sheprd_details, material, theme)
							else sessions_pane(focused, app.sheprd_details),
					}
				else false,
			},
		}
	end,
}
