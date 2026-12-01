-- The shared Spaces list and a local project-group view. Switching back to
-- Spaces restores its native search, keyboard stops and device layout.
local SHEPRD = "provider:sheprd"

local function button(text, message, to)
	return ui.row {
		align = "center", padding = "small", msg = message, to = to,
		ui.text { text, size = "small", truncate = true },
	}
end

local function new_group_button()
	return ui.row {
		class = "spaces-new-group",
		align = "center", gap = "small", padding = "small",
		msg = "new", tooltip = "New group",
		ui.icon { name = "folder-plus", size = "small" },
		ui.text { "New Group", size = "small", truncate = true },
	}
end

local function filter_button(active)
	return ui.row {
		class = if active then "spaces-tool spaces-tool-active" else "spaces-tool",
		align = "center", justify = "center", shrink = false,
		msg = "filter", tooltip = "Filter active and recently active spaces",
		ui.icon { name = "filter", size = "small" },
	}
end

local function active(row)
	local status = row.agent_status or "unknown"
	return status == "working" or status == "blocked" or status == "done"
		or (status == "idle" and row.recent_activity == true)
end

local function filtered_row(row)
	return ui.row {
		class = "spaces-active-row",
		align = "center", gap = "small", padding = "small", selected = row.focused,
		msg = { focus_workspace = row.id, endpoint = row.endpoint }, to = SHEPRD,
		context = { menu = "workspace", workspace = row.id, endpoint = row.endpoint },
		ui.icon { if row.linked then "git-branch" else "folder", size = "small" },
		ui.text { row.label, weight = if row.focused then "bold" else nil, truncate = true },
		ui.spacer(),
		if row.agent_status and row.agent_status ~= "idle" then ui.badge { row.agent_status } else false,
		if tonumber(row.added) and tonumber(row.added) > 0 then
			ui.text { `+{row.added}`, size = "small", tone = "muted" } else false,
		if tonumber(row.removed) and tonumber(row.removed) > 0 then
			ui.text { `-{row.removed}`, size = "small", tone = "muted" } else false,
	}
end

local function section(group, members, rows, mains)
	local id = if group then group.id else true
	table.insert(rows, ui.row {
		align = "center", gap = "small", accept = { drop = id },
		if group then button(if group.folded then "▸" else "▾", { project_group = "fold", id = id }, SHEPRD) else false,
		ui.row {
			align = "center", gap = "small", grow = true, padding = "small",
			msg = if group then { project_group = "open", id = id } else nil, to = if group then SHEPRD else nil,
			ui.icon { "folder", size = "small", style = { color = if group then group.color else nil } },
			ui.text { if group then group.name else "Ungrouped", weight = "semibold", truncate = true },
		},
		if group then button("×", { remove = id }) else false,
	})
	if group and group.folded then return end
	for _, row in members do
		table.insert(rows, ui.row {
			align = "center", gap = "small", padding = "small", selected = row.focused,
			carry = if row.linked and mains[row.project_key] then nil else { workspace = row.id },
			msg = { focus_workspace = row.id, endpoint = row.endpoint }, to = SHEPRD,
			context = { menu = "workspace", workspace = row.id, endpoint = row.endpoint },
			ui.icon { if row.linked then "git-branch" else "folder", size = "small" },
			ui.text { row.label, weight = if row.focused then "bold" else nil, truncate = true },
		})
	end
end

return mod {
	styles = {
		[".spaces-tool"] = { padding = { 5, 6 }, radius = 5, color = "muted-foreground" },
		[".spaces-tool:hover"] = { background = "list-hover", color = "foreground" },
		[".spaces-tool-active"] = { background = "accent/15", color = "foreground" },
		[".spaces-active-row"] = { padding = { 3, 6 }, radius = 4 },
		[".spaces-active-row:hover"] = { background = "list-hover" },
	},
	init = function(previous)
		return {
			grouped = previous and previous.grouped or false,
			filter = previous and previous.filter or false,
		}
	end,
	update = function(state, msg)
		if msg == "filter" then
			state.filter = not state.filter
		elseif msg == "toggle" then
			state.grouped = not state.grouped
			state.name, state.remove = nil, nil
		elseif msg == "new" then
			state.grouped = true
			state.name = ""
		elseif msg == "cancel" then state.name, state.remove = nil, nil
		elseif type(msg) == "table" and msg.edit then state.name = msg.value or ""
		elseif type(msg) == "table" and msg.create and state.name then
			local name = state.name
			state.name = nil
			return state, { { to = SHEPRD, msg = { project_group = "create", name = name } } }
		elseif type(msg) == "table" and msg.remove then state.remove = msg.remove
		elseif msg == "confirm" and state.remove then
			local id = state.remove
			state.remove = nil
			return state, { { to = SHEPRD, msg = { project_group = "remove", id = id } } }
		elseif type(msg) == "table" and msg.drop and msg.phase == "drop" and msg.carry then
			return state, { { to = SHEPRD, msg = { project_group = "move", workspace = msg.carry.workspace,
				id = if msg.drop == true then nil else msg.drop } } }
		end
	end,
	view = function(state, app)
		local sheprd = app.sheprd or {}
		local device
		for _, item in sheprd.devices or {} do
			if item.selected and item.project_groups then device = item end
		end
		local grouped = device and state.grouped
		local rows = {}
		if grouped then
			local by_group = { ungrouped = {} }
			local mains = {}
			for _, group in device.project_groups do by_group[group.id] = {} end
			for _, row in sheprd.workspaces or {} do
				if not row.group_session then
					if row.project_key and not row.linked then mains[row.project_key] = true end
					table.insert(by_group[row.project_group or "ungrouped"] or by_group.ungrouped, row)
				end
			end
			for _, group in device.project_groups do section(group, by_group[group.id], rows, mains) end
			section(nil, by_group.ungrouped, rows, mains)
		end
		local active_rows = {}
		if state.filter and not grouped then
			for _, row in sheprd.workspaces or {} do
				if not row.group_session and active(row) then
					table.insert(active_rows, filtered_row(row))
				end
			end
		end
		local height = sheprd.sidebar_title_height or 0
		return ui.column {
			grow = true, gap = "none",
			if height > 0 then ui.row {
				height = height, shrink = false, align = "center",
				if grouped then ui.text { "Project groups", weight = "bold", truncate = true } else
					ui.view { name = "sheprd", id = "sidebar_title", props = { region = "sidebar_title" } },
				if device then button(if grouped then "Spaces" else "Groups", "toggle") else false,
				if device then new_group_button() else false,
				if not grouped then filter_button(state.filter) else false,
			} else false,
			if grouped and state.name ~= nil then ui.input { id = "new-project-group", focus = true,
				value = state.name, placeholder = "Group name", change = { edit = true },
				submit = { create = true }, keys = { escape = "cancel" } } else false,
			if grouped and state.remove then ui.row { button("Remove group", "confirm"), button("Cancel", "cancel") } else false,
			if grouped then ui.column { grow = true, scroll = true, table.unpack(rows) }
			elseif state.filter then ui.column {
				grow = true, scroll = true, table.unpack(active_rows),
				if #active_rows == 0 then ui.text { "No active or recently active spaces", tone = "muted", padding = "normal" } else false,
			} else
				ui.view { name = "sheprd", id = "worktrees", props = { region = "worktrees" } },
		}
	end,
}
