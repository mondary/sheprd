-- The right pane: the focused worktree and the agents in it. Open it from
-- Details in the title bar.
local commit_graph = use "commit-graph"
local file_icon = use "sheprd-file-icon"

-- One line per row, whether a folder, a file or a change, so the list keeps
-- the same rhythm from top to bottom.
local ROW = 22

-- The lift of the selected row, as the Agents panel lifts its selected card.
local LIFT_SHADOW = "0 1px 2px #0000000f, 0 3px 10px #00000014"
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

local function list_row()
	return ui.row {
		align = "center", gap = "small", height = ROW, shrink = false,
		style = { padding = { x = 8 } },
	}
end

local function git_status_color(status: string?, theme: any): string?
	if not status or status == "" then
		return nil
	end
	if status == "?" or status == "??" or status == "A" or status == "AM" then
		return theme.added or theme.success or "success"
	elseif status == "U" or status == "UU" or status == "AA" or status == "DD"
		or status == "AU" or status == "UA" or status == "DU" or status == "UD"
	then
		return theme.removed or theme.danger or "danger"
	elseif string.find(status, "D", 1, true) then
		return theme.removed or theme.danger or "danger"
	elseif string.find(status, "R", 1, true) or string.find(status, "C", 1, true) then
		return theme.accent or theme.added or "accent"
	end
	return theme.dirty_ink or theme.dirty or theme.warning or "warning"
end

local function status_badge(status: string?): string?
	if not status or status == "" then
		return nil
	elseif status == "?" or status == "??" then
		return "U"
	elseif status == "U" then
		return "!"
	end
	return status
end

local function label_style(name: string, status: string?, ignored: boolean?, theme: any): { [string]: any }?
	local color = if ignored then nil else git_status_color(status, theme)
	if color then
		return { color = color }
	elseif ignored then
		return { color = theme.muted or "muted-foreground", opacity = 0.65 }
	elseif string.sub(name, 1, 1) == "." then
		return { color = theme.subtext or theme.muted or "muted-foreground" }
	end
	return nil
end

local function append_counts(row, added: string?, removed: string?, theme: any)
	if added and added ~= "0" and added ~= "-" then
		table.insert(row, ui.text {
			`+{added}`,
			size = "small",
			style = { color = theme.added or theme.success or "success", font = "mono" },
		})
	end
	if removed and removed ~= "0" and removed ~= "-" then
		table.insert(row, ui.text {
			`-{removed}`,
			size = "small",
			style = { color = theme.removed or theme.danger or "danger", font = "mono" },
		})
	end
end

local function choice(text, message, to)
	local row = list_row()
	row.msg, row.to = message, to
	table.insert(row, ui.icon { "folder", size = "small" })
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

local function parent_row(message, to, material)
	local row = list_row()
	row.class = "details-file-row"
	row.msg, row.to = message, to
	table.insert(row, file_icon { dir = true, open = true, root = true, material = material })
	table.insert(row, ui.text { "↑ Parent folder", truncate = true, tone = "muted" })
	return row
end

local function folder_row(name, message, to, status, ignored, material, theme)
	local row = list_row()
	row.class = "details-file-row"
	row.msg, row.to = message, to
	table.insert(row, file_icon { name = name, dir = true, open = false, ignored = ignored, material = material })
	table.insert(row, ui.row {
		grow = true,
		ui.text { name, truncate = true, style = label_style(name, status, ignored, theme) },
	})
	local color = if ignored then nil else git_status_color(status, theme)
	if color then
		table.insert(row, ui.text {
			"•",
			size = "small",
			weight = "bold",
			style = { color = color },
		})
	end
	return row
end

local function repo_row(repo, scope, provider, material)
	local row = list_row()
	row.class = "details-file-row"
	row.msg, row.to = { repository = repo, scope = scope }, provider
	table.insert(row, file_icon { dir = true, open = false, root = true, material = material })
	table.insert(row, ui.text { repo, truncate = true })
	return row
end

local function reveal_button(scope, path)
	return ui.row {
		class = "details-reveal",
		align = "center", gap = "small", padding = "small", shrink = false,
		msg = { scope = scope, reveal = path }, to = "provider:sheprd_details",
		tooltip = "Reveal in file manager",
		ui.icon { "folder-open", size = "small", style = { color = "#5b9bd5" } },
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

-- The gitcounts provider's entry for the focused checkout, preferring the one
-- that carries changed files and keeping an icon it found under an alias.
local function counts_for(focused: any, root: string?, gitcounts: any): any
	local all = gitcounts and gitcounts.counts
	if type(all) ~= "table" then
		return nil
	end
	local best, icon
	local function consider(value: any)
		if type(value) ~= "table" then
			return
		end
		if best == nil then
			best = value
		end
		if type(value.changes) == "table" and #value.changes > 0 then
			best = value
		end
		if icon == nil and type(value.icon) == "string" then
			icon = value.icon
		end
	end
	if root then
		consider(all[root])
	end
	if type(focused.label) == "string" then
		for key, value in all do
			if type(key) == "string" and string.match(key, "([^/]+)$") == focused.label then
				consider(value)
			end
		end
	end
	if best == nil then
		return nil
	end
	if best.icon == nil and icon ~= nil then
		local merged = {}
		for key, value in best do
			merged[key] = value
		end
		merged.icon = icon
		return merged
	end
	return best
end

local function file_row(file, material, theme)
	local row = list_row()
	row.class = "details-file-row"
	local ignored = file.ignored == true
	local status = if ignored then nil else file.git_status
	table.insert(row, file_icon {
		name = file.name,
		path = file.relative,
		dir = false,
		ignored = ignored,
		material = material,
	})
	table.insert(row, ui.row {
		grow = true,
		ui.text { file.name, truncate = true, style = label_style(file.name, status, ignored, theme) },
	})
	append_counts(row, file.added, file.removed, theme)
	local badge = status_badge(status)
	local color = git_status_color(status, theme)
	if badge and color then
		table.insert(row, ui.text {
			badge,
			size = "small",
			weight = "semibold",
			style = { color = color, font = "mono" },
		})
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
		table.insert(rows, parent_row({ directory = data.parent, scope = data.scope }, provider, material))
	end
	for _, file in data.files or {} do
		if file.dir then
			table.insert(rows, folder_row(
				file.name,
				{ directory = file.relative, scope = data.scope },
				provider,
				file.git_status,
				file.ignored == true,
				material,
				theme
			))
		else
			table.insert(rows, file_row(file, material, theme))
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
		row.class = "details-file-row"
		local path = change.path or ""
		local is_dir = string.sub(path, -1) == "/"
		local color = git_status_color(change.status, theme)
		table.insert(row, file_icon { path = path, dir = is_dir, material = material })
		table.insert(row, ui.text {
			change.status,
			size = "small",
			weight = "semibold",
			style = { color = color, font = "mono" },
		})
		table.insert(row, ui.row {
			grow = true,
			ui.text {
				path,
				size = "small",
				truncate = true,
				style = if color then { color = color } else nil,
			},
		})
		if change.counts then
			append_counts(row, change.counts[1], change.counts[2], theme)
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
	if loaded and #(data.repos or {}) > 1 then
		for _, repo in data.repos do
			table.insert(rows, repo_row(repo, data.scope, provider, material))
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

local STATUS_TONES = {
	blocked = "danger",
	done = "success",
	idle = "muted",
	unknown = "muted",
	working = "warning",
}

local function status_color(status: string?, theme: any): string
	local key = status or "unknown"
	local tint = theme.status and theme.status[key]
	if tint then return tint end
	if key == "blocked" then return theme.danger or "danger"
	elseif key == "working" then return theme.warning or "warning"
	elseif key == "done" then return theme.success or "success"
	end
	return theme.muted or "muted-foreground"
end

local function status_mark(status: string?, theme: any)
	local color = status_color(status, theme)
	if status == "working" then
		return ui.icon { "loader-circle", size = "small", spin = true, style = { color = color } }
	elseif status == "done" then
		return ui.icon { "circle-check", size = "small", style = { color = color } }
	end
	local size = if status == "blocked" then 8 elseif status == "idle" then 6 else 5
	return ui.row {
		width = size, height = size, shrink = false,
		style = {
			background = color,
			radius = size / 2,
			opacity = if status == "idle" then 0.55 else 1,
		},
	}
end

local function non_empty(value: any): string?
	return if type(value) == "string" and value ~= "" then value else nil
end

local function agent_title(agent: any): string
	return non_empty(agent.title)
		or non_empty(agent.pane_name)
		or non_empty(agent.tab)
		or non_empty(agent.name)
		or "Agent"
end

local function agent_activity(agent: any, title: string): string?
	local status = string.lower(agent.status or "")
	local title_lower = string.lower(title)
	local activity = non_empty(agent.activity)
	if activity then
		local lower = string.lower(activity)
		if lower ~= title_lower and lower ~= status then
			return activity
		end
	end
	local state = non_empty(agent.state)
	if state then
		local lower = string.lower(state)
		if lower ~= title_lower and lower ~= status then
			return state
		end
	end
	return nil
end

local function agent_card(agent: any, theme: any)
	local status = agent.status or "unknown"
	local title = agent_title(agent)
	local activity = agent_activity(agent, title)
	local focused = agent.focused == true
	local blocked = status == "blocked"
	local border_color = if blocked and theme.danger then `{theme.danger}66`
		elseif theme.sidebar then `{theme.sidebar}00`
		else nil
	local background = if focused then (theme.background or theme.active) else nil
	return ui.column {
		class = "details-agent",
		selected = focused,
		gap = "none",
		shrink = false,
		msg = { focus_pane = agent.pane, endpoint = agent.endpoint },
		context = { menu = "agent", pane = agent.pane, endpoint = agent.endpoint },
		to = "provider:sheprd",
		style = {
			gap = 3,
			padding = { x = 8, y = 6 },
			radius = 6,
			border = "all",
			border_color = border_color,
			background = background,
			shadow = if focused then LIFT_SHADOW else nil,
		},
		ui.row {
			align = "center",
			gap = "small",
			shrink = false,
			ui.row {
				width = 14, height = 14, shrink = false,
				align = "center", justify = "center",
				status_mark(status, theme),
			},
			ui.row {
				grow = true,
				ui.text {
					title,
					weight = if focused or agent.unread then "bold" else "semibold",
					truncate = true,
					style = { color = theme.foreground },
				},
			},
			if agent.drafted then ui.icon { "pencil", size = "small", tone = "muted" } else false,
			if agent.unread then ui.row {
				width = 6, height = 6, shrink = false,
				tooltip = "Unread",
				style = { background = theme.unread or theme.accent or "accent", radius = 3 },
			} else false,
			ui.badge { status, tone = STATUS_TONES[status] or "muted" },
		},
		if activity then ui.row {
			shrink = false,
			style = { padding = { left = 22 } },
			ui.text {
				activity,
				size = "small",
				tone = if blocked then "danger" else "muted",
				lines = 2,
				style = { color = if blocked then nil else theme.subtext },
			},
		} else false,
	}
end

local function agents_pane(agents: { any }, focused: any, theme: any)
	local rows = {}
	for _, agent in agents do
		-- Agents come from every listed device; the focused worktree is the
		-- selected device's, and another may use the same workspace id.
		if agent.workspace == focused.id and agent.endpoint == focused.endpoint then
			table.insert(rows, agent_card(agent, theme))
		end
	end
	if #rows == 0 then
		return ui.text { "No agents here", tone = "muted", style = { padding = { x = 8 } } }
	end
	return ui.column {
		grow = true,
		gap = "none",
		section_head("Agents", #rows),
		ui.column {
			grow = true,
			gap = "small",
			scroll = true,
			style = { padding = { y = 2 } },
			table.unpack(rows),
		},
	}
end

local CI_MARKS = { success = "✓", danger = "✕", accent = "◌", muted = "–" }

local function ci_color(tone: string?, theme: any): string
	return theme[tone or "muted"] or theme.muted or "muted-foreground"
end

-- CI on the default branch when the focused worktree has it out: the newest
-- commit's run and each check that failed or still runs. Sheprd opens the
-- links (`open_main_ci`), from its own copy of what is shown here.
local function ci_block(ci: any, theme: any)
	if not ci then return false end
	local rows = {
		ui.row {
			align = "center", gap = "small", shrink = false,
			style = { padding = { x = 8, y = 4 } },
			ui.text { ci.title, weight = "semibold" },
			ui.spacer(),
			ui.text { ci.summary, size = "small", style = { color = ci_color(ci.tone, theme) } },
		},
	}
	local commit = list_row()
	commit.class = "details-ci-commit"
	commit.msg, commit.to = { open_main_ci = true }, "provider:sheprd"
	commit.tooltip = "Open the runs on GitHub"
	table.insert(commit, ui.text { CI_MARKS[ci.tone] or "–", style = { color = ci_color(ci.tone, theme) } })
	table.insert(commit, ui.row { grow = true, ui.text { ci.headline, truncate = true } })
	table.insert(commit, ui.text { ci.short_oid, size = "small", tone = "muted", style = { font = "mono" } })
	table.insert(rows, commit)
	for index, check in ci.checks do
		if index > 8 then
			table.insert(rows, ui.text { `+{#ci.checks - 8} more`, size = "small", tone = "muted", style = { padding = { x = 8 } } })
			break
		end
		local row = list_row()
		row.class = "details-ci-check"
		if check.url then
			row.msg, row.to = { open_main_ci = true, check = index }, "provider:sheprd"
		end
		table.insert(row, ui.text { CI_MARKS[check.tone] or "–", size = "small", style = { color = ci_color(check.tone, theme), padding = { left = 12 } } })
		table.insert(row, ui.text { check.name, size = "small", truncate = true })
		table.insert(rows, row)
	end
	return ui.column { class = "sheprd-ci", shrink = false, gap = "none", table.unpack(rows) }
end

return mod {
	subscribe = { "provider/gitcounts", "provider/files", "provider/sheprd_details", "provider/material" },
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
		if not focused then
			return ui.column { class = "sheprd-right", grow = true, padding = "normal", ui.text { "No worktree in focus", tone = "muted" } }
		end
		-- The checkout whose icon the gitcounts provider copies into the
		-- image cache; a plain folder falls back to the files provider.
		local root = nil
		if type(focused.repo_key) == "string" then
			root = string.match(focused.repo_key, "^(.*)/%.git$") or focused.repo_key
		end
		if not root then
			root = focused.local_folder or focused.folder
		end
		if not root then
			local files = app.files
			if files and files.available and type(files.path) == "string" then
				root = files.path
			end
		end
		local local_counts = counts_for(focused, root, app.gitcounts)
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
			ci_block(sheprd.main_ci, theme),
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
			-- The project's own icon, at the column's foot, when its
			-- checkout has an icon.png. The row paints the sidebar behind
			-- the image, so the letterbox around a non-square icon is not
			-- black.
			if local_counts and local_counts.icon
				then ui.row {
					class = "details-icon",
					justify = "center",
					align = "center",
					shrink = false,
					style = { background = theme.sidebar, padding = { x = 8, y = 8 } },
					ui.image {
						src = local_counts.icon,
						fit = "contain",
						width = 220,
						height = 80,
						class = "details-icon-image",
					},
				}
				else false,
		}
	end,
}
