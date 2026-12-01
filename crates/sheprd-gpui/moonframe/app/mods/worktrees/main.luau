-- The shared Spaces list and a local project-group view. Switching back to
-- Spaces restores its native search, keyboard stops and device layout.
local SHEPRD = "provider:sheprd"

local function button(text, message, to)
	return ui.row {
		align = "center", padding = "small", msg = message, to = to,
		ui.text { text, size = "small", truncate = true },
	}
end

local function new_group_button(focused)
	local folder = focused and focused.local_folder or ""
	local name = if folder ~= "" then string.match(folder, "([^/]+)/?$") or "New group" else "New group"
	return ui.row {
		class = "spaces-new-group",
		align = "center", gap = "small", padding = "small",
		msg = { new_group = true, name = name, folder = folder }, tooltip = "New group from focused folder",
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

local function section(group, members, rows, mains, opened)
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
	if group then
		for _, member in group.members or {} do
			if not opened[member.key] then
				table.insert(rows, ui.row {
					class = "spaces-closed-member",
					align = "center", gap = "small", padding = "small",
					ui.row { width = 24 },
					ui.icon { "folder", size = "small", style = { color = "muted-foreground" } },
					ui.text { member.label, truncate = true, tone = "muted" },
					ui.spacer(),
					ui.badge { "closed" },
				})
			end
		end
	end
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
			view = previous and previous.view or (previous and previous.grouped and "groups" or "spaces"),
			filter = previous and previous.filter or false,
		}
	end,
	update = function(state, msg)
		if type(msg) == "table" and msg.view then
			state.view = msg.view
			state.name, state.remove = nil, nil
		elseif msg == "filter" then
			state.filter = not state.filter
		elseif msg == "toggle" then
			state.view = if state.view == "groups" then "spaces" else "groups"
			state.name, state.remove = nil, nil
		elseif type(msg) == "table" and msg.new_group then
			state.view = "groups"
			state.name = msg.name or "New group"
			state.group_folder = msg.folder or ""
		elseif msg == "new" then
			state.view = "groups"
			state.name = "New group"
		elseif msg == "cancel" then state.name, state.remove, state.group_folder = nil, nil, nil
		elseif type(msg) == "table" and msg.edit then state.name = msg.value or ""
		elseif type(msg) == "table" and msg.create and state.name then
			local name = state.name
			local folder = state.group_folder
			state.name = nil
			state.group_folder = nil
			return state, { { to = SHEPRD, msg = {
				project_group = "create", name = name, folder = folder,
			} } }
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
		local view = state.view or "spaces"
		local device
		for _, item in sheprd.devices or {} do
			if item.selected and item.project_groups then device = item end
		end
		local grouped = device and view == "groups"
		local rows = {}
		if grouped then
			local by_group = { ungrouped = {} }
			local mains, opened = {}, {}
			for _, group in device.project_groups do by_group[group.id] = {} end
			for _, row in sheprd.workspaces or {} do
				if not row.group_session then
					if row.project_key then opened[row.project_key] = true end
					if row.project_key and not row.linked then mains[row.project_key] = true end
					table.insert(by_group[row.project_group or "ungrouped"] or by_group.ungrouped, row)
				end
			end
			for _, group in device.project_groups do section(group, by_group[group.id], rows, mains, opened) end
			section(nil, by_group.ungrouped, rows, mains, opened)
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
		local focused
		for _, row in sheprd.workspaces or {} do
			if row.focused then focused = row end
		end
		return ui.column {
			grow = true, gap = "none",
			if height > 0 then ui.row {
				height = height, shrink = false, align = "center",
				if grouped then ui.text { "Groups", weight = "bold", truncate = true } else
					ui.view { name = "sheprd", id = "sidebar_title", props = { region = "sidebar_title" } },
				if device then button("Spaces", { view = "spaces" }) else false,
				if device then button("Groups", { view = "groups" }) else false,
				if device then new_group_button(focused) else false,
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
