-- The right pane: the focused worktree and the agents in it. Open it from
-- Details in the title bar.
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
	local pair = if index then folders.styles[index] else folders.root
	local icons = pair or folders.default or {}
	local icon = icons[if open then 2 else 1]
	return if icon then `{material.dir}/{icon}` else nil
end

local function material_image(src: string?)
	return if src then ui.image { src = src, fit = "contain", width = 16, height = 16 } else false
end

local function choice(text, message, to, icon)
	return ui.row {
		align = "center", gap = "small", msg = message, to = to, padding = "small",
		material_image(icon) or ui.icon { "folder", size = "small" },
		ui.text { text, truncate = true },
	}
end

local function reveal_button(scope, path)
	return ui.row {
		class = "details-reveal",
		align = "center", gap = "small", padding = { x = 6 }, shrink = false,
		msg = { scope = scope, reveal = path }, to = "provider:sheprd_details",
		tooltip = "Reveal in Finder",
		ui.icon { "folder", size = "small" },
		ui.text { "Reveal", size = "small", tone = "muted" },
	}
end

local function changed_file(name, path, added, removed, material)
	return ui.row {
		class = "details-change-row",
		align = "center", gap = "small", height = 22, shrink = false,
		material_image(material_icon(path, material)) or ui.icon { "file", size = "small" },
		ui.text { name, truncate = true },
		ui.spacer(),
		if added and added ~= "0" and added ~= "-" then ui.text { `+{added}`, size = "small", tone = "muted" } else false,
		if removed and removed ~= "0" and removed ~= "-" then ui.text { `-{removed}`, size = "small", tone = "muted" } else false,
	}
end

local function local_pane(tab, focused, data, material)
	if not focused.local_folder then return ui.text { "No local checkout", tone = "muted" } end
	if not data or data.scope ~= focused.local_folder then return ui.text { "Loading…", tone = "muted" } end
	local rows = {}
	local provider = "provider:sheprd_details"
	if tab == "files" then
		table.insert(rows, ui.row {
			align = "center", gap = "small", shrink = false,
			ui.row { grow = true, ui.text { if data.directory == "" then (data.scope or "Files") else data.directory, weight = "semibold", truncate = true } },
			reveal_button(data.scope, data.directory or ""),
		})
		if data.parent then
			table.insert(rows, choice("↑ Parent folder", { directory = data.parent, scope = data.scope }, provider, material_folder(nil, true, material)))
		end
		for _, file in data.files or {} do
			if file.dir then
				table.insert(rows, choice(`▸ {file.name}`, { directory = file.relative, scope = data.scope }, provider, material_folder(file.name, false, material)))
			else
				table.insert(rows, changed_file(file.name, file.relative, file.added, file.removed, material))
			end
		end
		if #rows == 0 then table.insert(rows, ui.text { "No files to show", tone = "muted" }) end
	else
		local git = data.git
		if not git then return ui.text { "No checkout found", tone = "muted" } end
		if #data.repos > 1 then
			for _, repo in data.repos do
				table.insert(rows, choice(repo, { repository = repo, scope = data.scope }, provider, material_folder(nil, false, material)))
			end
		end
		table.insert(rows, ui.row {
			align = "center", gap = "small", shrink = false,
			ui.row { grow = true, ui.text { git.path, weight = "bold", truncate = true } },
			reveal_button(data.scope, git.path),
		})
		table.insert(rows, ui.text { git.branch or "Unknown branch", tone = "muted" })
		table.insert(rows, ui.text { "Changes", weight = "semibold" })
		for _, change in git.changes or {} do
			table.insert(rows, ui.row {
				class = "details-change-row",
				align = "center", gap = "small", height = 22, shrink = false,
				material_image(material_icon(change.path, material)) or ui.icon { "file", size = "small" },
				ui.text { change.status, size = "small" },
				ui.row { grow = true, ui.text { change.path, size = "small", truncate = true } },
				if change.counts then ui.text { `+{change.counts[1]} −{change.counts[2]}`, size = "small" } else false,
			})
		end
		if not git.changes or #git.changes == 0 then table.insert(rows, ui.text { if git.changes then "Clean" else "Status unavailable", tone = "muted" }) end
		table.insert(rows, ui.text { "History", weight = "semibold" })
		for _, commit in git.commits or {} do
			table.insert(rows, ui.row {
				class = "details-history-row",
				align = "center", height = 22, shrink = false,
				ui.row { grow = true, ui.text { commit, size = "small", truncate = true } },
			})
		end
	end
	return ui.column { grow = true, scroll = true, gap = "small", table.unpack(rows) }
end

return mod {
	subscribe = { "provider/sheprd_details", "provider/material" },
	init = function(previous)
		return previous or {}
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
		if not focused then
			return ui.column { class = "sheprd-right", grow = true, padding = "normal", ui.text { "No worktree in focus", tone = "muted" } }
		end
		local rows = {}
		for _, agent in sheprd.agents do
			-- Agents come from every listed device; the focused worktree is the
			-- selected device's, and another may use the same workspace id.
			if agent.workspace == focused.id and agent.endpoint == focused.endpoint then
				table.insert(rows, ui.row {
					class = "details-agent",
					align = "center",
					gap = "small",
					msg = { focus_pane = agent.pane, endpoint = agent.endpoint },
					to = "provider:sheprd",
					ui.text { agent.name or "agent", truncate = true },
					ui.spacer(),
					ui.badge { agent.status },
				})
			end
		end
		return ui.column {
			class = "sheprd-right",
			grow = true,
			gap = "normal",
			padding = "normal",
			style = { background = theme.sidebar },
			ui.row { choice("Files", { tab = "files" }), choice("Git", { tab = "git" }), choice("Agents", { tab = "agents" }) },
			ui.text { focused.label, class = "details-title", size = "large", weight = "bold", truncate = true },
			if state.tab == "agents"
				then (if #rows > 0 then ui.column { grow = true, scroll = true, table.unpack(rows) } else ui.text { "No agents here", tone = "muted" })
				else local_pane(state.tab or "git", focused, app.sheprd_details, material),
		}
	end,
}
