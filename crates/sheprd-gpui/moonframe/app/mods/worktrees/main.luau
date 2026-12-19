-- Spaces: sessions grouped by their parent folder, with one session pinned
-- as the group's lead. The groups form themselves from the sessions' folders;
-- a lead is a real session, never a separate kind of agent.
local SHEPRD = "provider:sheprd"
local STATUS_FILTERS = { "all", "working", "blocked", "done", "idle", "unknown" }
local STATUS_ORDER = { blocked = 0, working = 1, done = 2, idle = 3, unknown = 4 }
local UNGROUPED = "__ungrouped"
local worktree_row = use "sheprd-row"
local status_dot = use "sheprd-status-dot"

local function t(id, args)
	return ui.t(id, args)
end

local function button(text, message, to, tooltip)
	return ui.row {
		class = "spaces-tool", align = "center", padding = "small", msg = message, to = to, tooltip = tooltip,
		ui.text { text, size = "small", truncate = true },
	}
end

local function new_session_button()
	return ui.row {
		class = "spaces-tool", align = "center", justify = "center",
		shrink = false, width = 22, height = 22,
		msg = { command = "new_workspace" }, to = SHEPRD, tooltip = t("worktrees-new-session"),
		ui.icon { name = "plus", size = "small" },
	}
end

local function command_button()
	return ui.row {
		class = "spaces-tool", align = "center", justify = "center", shrink = false, width = 22, height = 22,
		msg = { command = "command_palette" }, to = SHEPRD, tooltip = t("worktrees-command-palette"),
		ui.icon { name = "command", size = "small" },
	}
end

local function sidebar_toggle_button()
	return ui.row {
		class = "spaces-tool", align = "center", justify = "center", shrink = false, width = 22, height = 22,
		msg = { command = "toggle_sidebar" }, to = SHEPRD, tooltip = t("worktrees-toggle-sidebar"),
		ui.icon { name = "panel-left", size = "small" },
	}
end

local function filter_button(active)
	return ui.row {
		class = if active then "spaces-tool spaces-tool-active" else "spaces-tool",
		align = "center", justify = "center", shrink = false,
		msg = "filter", tooltip = t("worktrees-filter-sessions"),
		ui.icon { name = "filter", size = "small" },
	}
end

-- The quick way in: one click shows today's sessions, whatever their status.
local function today_button(active)
	return ui.row {
		class = if active then "spaces-tool spaces-tool-active" else "spaces-tool",
		align = "center", gap = "small", shrink = false, height = 20,
		msg = { today = not active }, tooltip = t("worktrees-today-tooltip"),
		ui.icon { name = "calendar-days", size = "small" },
		ui.text { t("worktrees-today"), size = "small" },
	}
end

local function collapse_button(collapsed)
	return ui.row {
		class = "spaces-tool", align = "center", justify = "center", shrink = false, width = 22, height = 22,
		msg = { collapse_all = not collapsed }, tooltip = if collapsed then t("worktrees-expand-all") else t("worktrees-collapse-all"),
		ui.icon { name = if collapsed then "chevron-down" else "chevron-up", size = "small" },
	}
end

local function row_has_status(row, status, agents_by_workspace)
	if row.agent_status == status then return true end
	local key = `{row.endpoint or ""}\0{row.id or ""}`
	for _, agent in agents_by_workspace[key] or {} do
		if agent.status == status then return true end
	end
	return false
end

local function status_matches(row, filters, agents_by_workspace)
	if #filters == 0 then return true end
	for _, status in filters do
		if row_has_status(row, status, agents_by_workspace) then return true end
	end
	return false
end

local function today_matches(row, wanted, pinned)
	if not wanted or pinned then return true end
	-- Agent work, or a session brought to the front: both count as used.
	return row.worked_today == true or row.used_today == true
end

local function search_matches(row, query)
	if query == "" then return true end
	local words = string.lower(table.concat({
		tostring(row.label or ""), tostring(row.branch or ""), tostring(row.note or ""),
		tostring(row.local_folder or ""), tostring(row.folder or ""), tostring(row.project_key or ""),
		tostring(row.agent_status or ""),
	}, " "))
	return string.find(words, string.lower(query), 1, true) ~= nil
end

local function status_selected(statuses, status)
	for _, selected in statuses do
		if selected == status then return true end
	end
	return false
end

local function toggle_status(statuses, status)
	if status == "all" then return {} end
	local result, found = {}, false
	for _, selected in statuses do
		if selected == status then found = true else table.insert(result, selected) end
	end
	if not found then table.insert(result, status) end
	return result
end

-- The folder a session belongs to: the parent of its checkout. A linked
-- worktree counts as its main checkout, so its group is the repository's.
local function group_of(row)
	local folder = row.project_key or row.local_folder or row.folder
	if type(folder) ~= "string" or folder == "" then return nil end
	if folder == "/" then return "/" end
	if string.match(folder, "^%a:[/\\]$") then return folder end
	local parent = string.match(folder, "^(.*)[/\\][^/\\]+$")
	if parent == "" and string.sub(folder, 1, 1) == "/" then return "/" end
	if not parent or parent == "" then return nil end
	return parent
end

local function group_name(key)
	if key == UNGROUPED then return t("worktrees-no-folder") end
	return string.match(key, "([^/\\]+)$") or key
end

-- One hue per group folder, stable across launches so the eye can learn
-- where a project lives without reading its name.
local GROUP_COLORS = { "#e06c75", "#98c379", "#61afef", "#c678dd", "#e5c07b", "#56b6c2", "#d19a66", "#7f9cf5" }

local function group_color(key)
	if key == UNGROUPED then return nil end
	local hash = 0
	for index = 1, #key do hash = (hash * 31 + string.byte(key, index)) % 65521 end
	return GROUP_COLORS[(hash % #GROUP_COLORS) + 1]
end

-- The sidebar badge's counts arrive already signed ("+414", "-151"), so a
-- row shows them as they are; a plain number takes the sign it is given.
local function count_text(text: any, sign: string): string?
	if type(text) ~= "string" or text == "" then return nil end
	local digits = string.gsub(text, "[+%-−]", "")
	local value = tonumber(digits)
	if not value or value <= 0 then return nil end
	if string.find(text, "+", 1, true) or string.find(text, "-", 1, true) or string.find(text, "−", 1, true) then
		return text
	end
	return `{sign}{text}`
end

local function worst_status(sessions)
	local worst = "unknown"
	for _, row in sessions do
		local status = row.agent_status or "unknown"
		if (STATUS_ORDER[status] or 4) < (STATUS_ORDER[worst] or 4) then worst = status end
	end
	return worst
end

-- A group stores its leads as a list; older saves kept one session id.
local function lead_ids(value)
	if type(value) == "string" then return { value } end
	local ids = {}
	if type(value) == "table" then
		for _, id in ipairs(value) do
			if type(id) == "string" then table.insert(ids, id) end
		end
	end
	return ids
end

local function lead_lookup(ids)
	local lookup = {}
	for _, id in ipairs(ids) do lookup[id] = true end
	return lookup
end

local function fallback_lead_key(group, section)
	if section and section.device and section.device.id == "local" then return group.folder end
	return nil
end

local function group_lead_ids(leads, key, fallback)
	local value = leads[key]
	if value == nil and fallback then value = leads[fallback] end
	return lead_ids(value)
end

local function lead_star(row, group, leads, theme)
	local is_lead = leads[row.id] == true
	return ui.row {
		class = if is_lead then "spaces-lead-star spaces-lead-star-on" else "spaces-lead-star",
		align = "center", justify = "center", shrink = false, width = 16, height = 16,
		msg = { set_lead = { group = group, session = row.id } },
		tooltip = if is_lead then t("worktrees-remove-lead") else t("worktrees-make-lead"),
		ui.icon { name = if is_lead then "star-fill" else "star", size = "small", style = { color = if is_lead then theme.accent else theme.muted } },
	}
end

-- A pinned project stays listed in Today even when no session in it was used
-- today; it only speaks to the Today preset, not to the status filters.
local function pin_group_button(group, pinned, theme)
	return ui.row {
		class = if pinned then "spaces-pin spaces-pin-on" else "spaces-pin",
		align = "center", justify = "center", shrink = false, width = 16, height = 16,
		msg = { pin_group = group },
		tooltip = if pinned then t("worktrees-pin-stop") else t("worktrees-pin-start"),
		ui.icon { name = "pin", size = "small", style = { color = if pinned then theme.accent else theme.muted } },
	}
end

local function session_row(row, group, lead, filtered, layout, theme, mains)
	local secondary = if row.focused and row.branch and row.branch ~= row.label then row.branch else (if row.focused then row.note else nil)
	local label = ui.text { row.label, truncate = true, weight = if row.focused then "bold" else "normal" }
	if row.dormant and not row.focused then label.style = { color = theme.muted } end
	return worktree_row {
		class = if row.child then "worktree-row worktree-child" else "worktree-row",
		selected = row.focused,
		layout = layout,
		theme = theme,
		indent = if row.child then layout.child_indent or 16 else 0,
		nest = layout.nest or 0,
		msg = { focus_workspace = row.id, endpoint = row.endpoint },
		context = { menu = "workspace", workspace = row.id, endpoint = row.endpoint },
		tooltip = row.label,
		carry = if row.linked and mains[`{row.endpoint or ""}\0{row.project_key or ""}`] then nil else { workspace = row.id },
		to = SHEPRD,
		ui.row {
			align = "center", style = { gap = layout.gap or 6 },
			status_dot { status = row.agent_status, theme = theme, height = layout.line or 16 },
			ui.column {
				grow = true, gap = "none",
				ui.row { align = "center", gap = "small", label },
				if secondary then ui.text { secondary, truncate = true, size = "small", style = { color = theme.muted } } else false,
			},
			if row.muted then ui.icon { "bell-off", size = "small", style = { color = theme.muted }, tooltip = t("worktrees-notifications-muted") } else false,
			if row.teleported then ui.icon { "send", size = "small", style = { color = theme.accent }, tooltip = t("worktrees-teleported") } else false,
			if row.dirty then ui.icon { "pencil", size = "small", style = { color = theme.warning } } else false,
			if row.ahead and row.ahead > 0 then ui.text { `↑{row.ahead}`, size = "small", style = { color = theme.accent } } else false,
			if row.behind and row.behind > 0 then ui.text { `↓{row.behind}`, size = "small", style = { color = theme.muted } } else false,
			if row.pr then ui.text { row.pr, size = "small", style = { color = row.pr_color or theme.muted } } else false,
			if count_text(row.added, "+") then ui.text { count_text(row.added, "+"), size = "small", style = { color = theme.added or theme.success } } else false,
			if count_text(row.removed, "−") then ui.text { count_text(row.removed, "−"), size = "small", style = { color = theme.removed or theme.danger } } else false,
			if row.group then ui.row {
				msg = { toggle_repository = row.group, endpoint = row.endpoint }, to = SHEPRD,
				tooltip = if row.collapsed then t("worktrees-show-worktrees") else t("worktrees-hide-worktrees"),
				ui.icon { if row.collapsed then "chevron-right" else "chevron-down", size = "small", style = { color = theme.muted } },
			} else false,
			lead_star(row, group, lead, theme),
		},
	}
end

-- The collapsed sidebar's tile: the project's own letters and colour, with
-- its agent's state on the corner.
local function rail_tile(row, theme)
	local tile = row.repo_tile
	return ui.row {
		class = "worktree-tile",
		selected = row.focused,
		align = "center", justify = "center",
		width = 46, height = 46, shrink = false,
		msg = { focus_workspace = row.id, endpoint = row.endpoint }, to = SHEPRD,
		context = { menu = "workspace", workspace = row.id, endpoint = row.endpoint },
		tooltip = row.label,
		style = { radius = 9, background = if tile then tile.background else nil },
		if tile
			then ui.text { tile.letters, weight = "semibold", size = "small", style = { color = tile.foreground } }
			else ui.icon { "folder", size = "small", style = { color = theme.subtext } },
		ui.row {
			float = { at = "bottom-right", inset = -2 },
			status_dot { status = row.agent_status, theme = theme, height = 14 },
		},
	}
end

local function rail_view(devices, workspaces, theme)
	local tiles = {
		ui.row {
			class = "spaces-tool",
			align = "center", justify = "center", width = 46, height = 32, shrink = false,
			msg = { command = "toggle_sidebar" }, to = SHEPRD, tooltip = t("worktrees-expand-sidebar"),
			ui.icon { name = "panel-left", size = "small" },
		},
	}
	for _, device in devices do
		if not device.collapsed then
			for _, row in device.workspaces or {} do
				if not row.group_session then table.insert(tiles, rail_tile(row, theme)) end
			end
		end
	end
	if #tiles == 1 and #devices == 0 then
		for _, row in workspaces do
			if not row.group_session then table.insert(tiles, rail_tile(row, theme)) end
		end
	end
	return ui.column {
		class = "sheprd-rail-list",
		grow = true, gap = "none",
		style = { background = theme.sidebar, padding = { x = 9, y = 6 } },
		ui.column {
			grow = true, scroll = true, scrollbar = false,
			gap = "small", align = "center",
			table.unpack(tiles),
		},
	}
end

return mod {
	styles = {
		[".spaces-tool"] = { padding = { 2, 3 }, radius = 4, color = "muted-foreground" },
		[".spaces-tool:hover"] = { background = "list-hover", color = "foreground" },
		[".spaces-tool-active"] = { background = "accent/15", color = "foreground" },
		[".spaces-group"] = { radius = 5 },
		[".spaces-group:hover"] = { background = "list-hover" },
		-- A device's name above its groups, while several devices are listed.
		[".spaces-device"] = { color = "muted-foreground" },
		[".spaces-lead-star"] = { radius = 3 },
		[".spaces-lead-star:hover"] = { background = "list-hover" },
		[".spaces-pin"] = { radius = 3 },
		[".spaces-pin:hover"] = { background = "list-hover" },
		[".spaces-fold"] = { width = 18, height = 18, radius = 3, color = "muted-foreground" },
		[".spaces-fold:hover"] = { background = "list-hover", color = "foreground" },
	},
	init = function(previous)
		return {
			status_filters = {},
			status_open = false,
			today = false,
			query = "",
			collapsed = {},
			leads = previous and previous.leads or {},
			pins = previous and previous.pins or {},
			show_hidden = false,
		}
	end,
	update = function(state, msg)
		local announce_filter = false
		if msg == "filter" then
			-- Opening the panel changes nothing: the user picks a filter
			-- there instead of finding yesterday's selection applied.
			state.status_open = not state.status_open
			state.show_hidden = false
		elseif type(msg) == "table" and msg.today ~= nil then
			state.today = msg.today == true
			if state.today then
				-- Today is a preset: recent work, whatever the status.
				state.status_filters = {}
			end
			state.status_open = true
			state.show_hidden = false
			announce_filter = true
		elseif type(msg) == "table" and msg.status_filter then
			-- A status is another choice, not something added to Today.
			state.today = false
			state.status_filters = toggle_status(state.status_filters, msg.status_filter)
			state.status_open = true
			state.show_hidden = false
			announce_filter = true
		elseif type(msg) == "table" and msg.query ~= nil then
			state.query = msg.value or ""
			state.show_hidden = false
			announce_filter = true
		elseif msg == "clear-query" then
			state.query = ""
			state.show_hidden = false
			announce_filter = true
		elseif type(msg) == "table" and msg.set_lead then
			local group = msg.set_lead.group
			local session = msg.set_lead.session
			if group then
				local prefix, folder = string.match(group, "^(.-)\0(.+)$")
				local fallback = if prefix == "local" then folder else nil
				local ids = group_lead_ids(state.leads, group, fallback)
				if session == nil then
					ids = {}
				else
					local found
					for index, id in ipairs(ids) do
						if id == session then
							found = index
							break
						end
					end
					if found then table.remove(ids, found) else table.insert(ids, session) end
				end
				if fallback then state.leads[fallback] = nil end
				state.leads[group] = if #ids > 0 then ids else nil
			end
		elseif type(msg) == "table" and msg.pin_group then
			local key = msg.pin_group
			if state.pins[key] == true then
				state.pins[key] = nil
			else
				state.pins[key] = true
			end
		elseif type(msg) == "table" and msg.fold_group then
			local key = msg.fold_group
			state.collapsed[key] = not (state.collapsed[key] == true)
		elseif type(msg) == "table" and msg.collapse_all ~= nil then
			if msg.collapse_all then
				state.collapsed = {}
				for _, key in state.groups or {} do state.collapsed[key] = true end
			else
				state.collapsed = {}
			end
		elseif msg == "show-hidden" then
			state.show_hidden = true
		elseif msg == "hide-hidden" then
			state.show_hidden = false
		end
		if announce_filter then
			-- A search looks through every session, ignoring Today, so the
			-- keyboard shortcut only stays inside Today while its filter
			-- actually applies.
			return state, {
				{ to = SHEPRD, msg = {
					workspace_today_filter = state.today == true and (state.query or "") == "",
				} },
			}
		end
	end,
	view = function(state, app)
		local sheprd = app.sheprd or {}
		local devices = sheprd.devices or {}
		local theme = app.sheprd_theme or {}
		local layout = sheprd.layout or {}
		local all_workspaces = sheprd.workspaces or {}
		if sheprd.sidebar_visible == false and not sheprd.section then
			return rail_view(devices, all_workspaces, theme)
		end
		local agents_by_workspace = {}
		for _, agent in sheprd.agents or {} do
			if agent.workspace then
				local key = `{agent.endpoint or ""}\0{agent.workspace}`
				agents_by_workspace[key] = agents_by_workspace[key] or {}
				table.insert(agents_by_workspace[key], agent)
			end
		end

		-- One section per listed device, its folder groups inside it: All
		-- devices names each device above its groups, a single device keeps
		-- the plain folder list. A remote session groups by the parent of
		-- its own folder, as a local one does.
		local mains = {}
		local function build(rows, endpoint)
			local groups, order = {}, {}
			local function add(row)
				if row.group_session then return end
				if row.project_key and not row.linked then mains[`{row.endpoint or endpoint}\0{row.project_key}`] = true end
				local folder = group_of(row) or UNGROUPED
				local key = `{row.endpoint or endpoint}\0{folder}`
				if not groups[key] then
					groups[key] = { key = key, folder = folder, name = group_name(folder), sessions = {} }
					table.insert(order, key)
				end
				table.insert(groups[key].sessions, row)
			end
			for _, row in rows do add(row) end
			table.sort(order, function(left, right)
				if groups[left].folder == UNGROUPED then return false end
				if groups[right].folder == UNGROUPED then return true end
				return string.lower(groups[left].name) < string.lower(groups[right].name)
			end)
			return groups, order
		end
		local sections = {}
		for _, device in devices do
			if not device.collapsed then
				local groups, order = build(device.workspaces or {}, device.id or "")
				if #order > 0 then table.insert(sections, { device = device, groups = groups, order = order }) end
			end
		end
		if #sections == 0 then
			local groups, order = build(all_workspaces, "")
			if #order > 0 then table.insert(sections, { device = nil, groups = groups, order = order }) end
		end
		local multi_device = #devices > 1

		-- Dense rows whatever the configured layout: the Spaces column reads
		-- at a glance, so each line stays close to the text it carries.
		local compact = {
			padding = 4, inset = 0, row_padding = 1, spacing = 0, style_padding = 0,
			child_indent = 14, nest = 0, gap = 4, line = 16, radius = 4,
		}
		local today_count = 0
		local searching = state.query ~= ""
		local filtering = #state.status_filters > 0 or searching or state.today
		local all_count, status_counts = 0, {}
		for _, status in STATUS_FILTERS do status_counts[status] = 0 end
		for _, section in sections do
			for _, key in section.order do
				for _, row in section.groups[key].sessions do
					all_count += 1
					if row.worked_today == true or row.used_today == true then today_count += 1 end
					for _, status in STATUS_FILTERS do
						if status ~= "all" and row_has_status(row, status, agents_by_workspace) then
							status_counts[status] += 1
						end
					end
				end
			end
		end

		local rows, visible_keys, hidden = {}, {}, 0
		local function device_header(section)
			local count = 0
			for _, key in section.order do count += #section.groups[key].sessions end
			local device = section.device
			local label = device and device.label or t("worktrees-device")
			local icon = if device and device.id ~= "local" then "server" else "laptop"
			return ui.row {
				class = "spaces-device",
				align = "center", gap = "small", shrink = false, height = 30,
				style = { padding = { x = 8, y = 4 }, background = "muted", radius = 5 },
				ui.icon { icon, size = "small", style = { color = "muted-foreground" } },
				ui.text { (string.gsub(label, "^%l", string.upper)), weight = "bold", size = "small", truncate = true },
				ui.spacer(),
				ui.text { tostring(count), size = "small", tone = "muted" },
			}
		end
		for _, section in sections do
			local section_start = #rows
			if multi_device and section.device then
				if #rows > 0 then table.insert(rows, ui.row { height = 6, shrink = false }) end
				table.insert(rows, device_header(section))
			end
			for _, key in section.order do
			local group = section.groups[key]
			local pinned = state.pins[key] == true
			local name_match = searching and string.find(string.lower(group.name), string.lower(state.query), 1, true) ~= nil
			local matching = {}
			for _, row in group.sessions do
				local search_match = search_matches(row, state.query)
				local included
				if searching then
					-- A search looks through every session, not only those the
					-- Today or status filters kept, so a project outside today
					-- can be found and opened (which brings it into Today).
					included = name_match or search_match
				else
					included = status_matches(row, state.status_filters, agents_by_workspace)
						and today_matches(row, state.today, pinned)
						and (name_match or search_match)
				end
				if included then
					table.insert(matching, row)
				end
			end
			local visible = #matching > 0
			if visible or state.show_hidden then
				table.insert(visible_keys, key)
				local folded = state.collapsed[key] == true
				local leads = lead_lookup(group_lead_ids(state.leads, key, fallback_lead_key(group, section)))
				local lead_rows = {}
				for _, row in group.sessions do
					if leads[row.id] then
						local lead_matches
						if searching then
							lead_matches = name_match or search_matches(row, state.query)
						else
							lead_matches = status_matches(row, state.status_filters, agents_by_workspace)
								and today_matches(row, state.today, pinned)
								and search_matches(row, state.query)
						end
						if lead_matches then table.insert(lead_rows, row) end
					end
				end
				local count = if filtering then `{tostring(#matching)}/{tostring(#group.sessions)}` else tostring(#group.sessions)
				-- The group's dot says what the list shows: the worst status
				-- among the matching sessions, never one the filter hid.
				local group_status = if #matching > 0 then worst_status(matching) else worst_status(group.sessions)
				-- One hue per folder, as the manual project groups colour theirs.
				local color = group_color(group.folder)
				local group_style = { gap = 4 }
				if color then group_style.background = `{color}14` end
				table.insert(rows, ui.row {
					class = "spaces-group",
					align = "center", shrink = false, height = 20, style = group_style,
					msg = { fold_group = key }, tooltip = if folded then t("worktrees-show-sessions") else t("worktrees-hide-sessions"),
					ui.row {
						class = "spaces-fold", align = "center", justify = "center", shrink = false,
						ui.icon { if folded then "chevron-right" else "chevron-down", size = "small" },
					},
					ui.icon { "folder", size = "small", style = { color = color or theme.muted } },
					ui.text { group.name, weight = "semibold", size = "small", truncate = true, style = { color = color or theme.foreground } },
					ui.text { count, size = "small", tone = "muted" },
					if #lead_rows > 0 then ui.badge { t("worktrees-lead") } else false,
					ui.spacer(),
					pin_group_button(key, pinned, theme),
					status_dot { status = group_status, theme = theme },
				})
				if not folded then
					for _, lead_row in ipairs(lead_rows) do
						table.insert(rows, session_row(lead_row, key, leads, false, compact, theme, mains))
					end
					for _, row in group.sessions do
						local search_match = search_matches(row, state.query)
						local included
						if searching then
							included = name_match or search_match
						else
							included = status_matches(row, state.status_filters, agents_by_workspace)
								and today_matches(row, state.today, pinned)
								and (name_match or search_match)
						end
						if not leads[row.id] and included then
							table.insert(rows, session_row(row, key, leads, false, compact, theme, mains))
						end
					end
					if #matching == 0 then
						table.insert(rows, ui.row {
							class = "spaces-empty-group", align = "center", height = 18,
							style = { padding = { x = 6 } },
							ui.text { t("worktrees-no-matching-session"), size = "small", tone = "muted" },
						})
					end
				end
			else
				hidden += 1
			end
			end
			if multi_device and section.device and #rows == section_start + 1 then table.remove(rows) end
		end

		local status_rows = {}
		if state.status_open then
			-- Statuses are one choice; Today is the other: recent work,
			-- whatever the status. Picking either clears the other, so the
			-- list always matches what the chips say.
			local chips = {}
			table.insert(chips, ui.row {
				class = if #state.status_filters == 0 and not state.today then "spaces-tool spaces-tool-active" else "spaces-tool",
				align = "center", gap = "small", shrink = false, height = 20,
				msg = { status_filter = "all" }, tooltip = t("worktrees-all-sessions", { count = all_count }),
				ui.text { t("worktrees-all"), size = "small" },
			})
			for _, status in { "working", "blocked", "done", "idle", "unknown" } do
				table.insert(chips, ui.row {
					class = if status_selected(state.status_filters, status)
						then "spaces-tool spaces-tool-active" else "spaces-tool",
					align = "center", justify = "center", shrink = false, width = 22, height = 20,
					msg = { status_filter = status },
					tooltip = t("worktrees-status-count", { status = t("worktrees-status-" .. status), count = status_counts[status] }),
					status_dot { status = status, theme = theme, height = 10 },
				})
			end
			table.insert(status_rows, ui.row { align = "center", style = { gap = 4 }, table.unpack(chips) })
			table.insert(status_rows, ui.row {
				class = if state.today then "spaces-tool spaces-tool-active" else "spaces-tool",
				align = "center", gap = "small", shrink = false, height = 20,
				msg = { today = not state.today },
				tooltip = t("worktrees-today-count", { count = today_count }),
				ui.icon { "calendar-days", size = "small" },
				ui.text { t("worktrees-today-any-status"), size = "small", truncate = true },
			})
		end

		local any_collapsed = #visible_keys > 0
		for _, key in visible_keys do
			if state.collapsed[key] ~= true then any_collapsed = false end
		end
		state.groups = visible_keys

		return ui.column {
			grow = true, gap = "none",
			ui.column {
				gap = "none", shrink = false,
				ui.row {
					class = "spaces-toolbar", height = 26, shrink = false, align = "center", style = { gap = 2 },
					ui.text { t("worktrees-spaces"), weight = "bold", truncate = true, size = "small" },
					today_button(state.today),
					ui.spacer(),
					new_session_button(), command_button(),
					collapse_button(any_collapsed),
					filter_button(state.status_open or #state.status_filters > 0 or state.today),
					sidebar_toggle_button(),
				},
				ui.row {
					align = "center", style = { gap = 4, padding = { x = 6, y = 3 } },
					ui.input {
						id = "spaces-search", grow = true, value = state.query,
						placeholder = t("worktrees-search"), change = { query = true },
						keys = { escape = "clear-query" },
					},
					if state.query ~= "" then button("×", "clear-query") else false,
				},
				if state.status_open then ui.column {
					class = "spaces-status-filters", style = { gap = 3, padding = { x = 6, y = 3 } },
					table.unpack(status_rows),
				} else false,
			},
			ui.column {
				grow = true, scroll = true, scrollbar = false,
				ui.column { shrink = false, gap = "none", table.unpack(rows) },
				if #rows == 0 then ui.row { style = { padding = { x = 6 } }, ui.text { t("worktrees-no-matching-sessions"), tone = "muted" } } else false,
			},
			if hidden > 0 and not state.show_hidden then ui.row {
				class = "spaces-hidden-groups", align = "center", shrink = false, height = 20,
				style = { gap = 4, padding = { x = 6 } },
				ui.text { t("worktrees-hidden-groups", { count = hidden }), size = "small", tone = "muted" },
				ui.spacer(),
				button(t("worktrees-show-all"), "show-hidden"),
			} elseif state.show_hidden then ui.row {
				class = "spaces-hidden-groups", align = "center", shrink = false, height = 20,
				style = { gap = 4, padding = { x = 6 } },
				ui.text { t("worktrees-showing-empty"), size = "small", tone = "muted" },
				ui.spacer(),
				button(t("worktrees-hide"), "hide-hidden"),
			} else false,
		}
	end,
}
