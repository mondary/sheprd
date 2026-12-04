-- A checkout's history as a compact graph: one row per commit, its lane
-- drawn down the left, its refs as labelled pills, then its subject, short
-- hash and author. The Details pane's History list uses it.

type Commit = {
	sha: string?,
	short: string?,
	parents: { string }?,
	author: string?,
	subject: string?,
	refs: { string }?,
	tags: { string }?,
}

type Props = {
	commits: { Commit }?,
	compact: boolean?,
	row_height: number?,
}

local LANE_COLORS = { "#4da3f5", "#a78bfa", "#6ee7b7", "#fbbf24", "#fda4af", "#7dd3fc" }

local function graph_cell(commit: Commit, index: number, height: number)
	local lane = LANE_COLORS[(index % #LANE_COLORS) + 1]
	local line = ui.row {
		class = "commit-graph-line",
		style = { background = if commit.parents and #commit.parents > 0 then lane else nil },
		width = 2, height = height,
	}
	return ui.column {
		class = "commit-graph-cell",
		align = "center", justify = "center", width = 18, shrink = false,
		height = height,
		ui.row {
			style = { background = lane, radius = 999 },
			width = 8, height = 8,
		},
		line,
	}
end

local function ref_pill(ref: string)
	return ui.text { ref, class = "commit-graph-ref", size = "small", truncate = true }
end

local function commit_row(commit: Commit, index: number, height: number)
	local row = ui.row {
		class = "commit-graph-row",
		align = "center", gap = "small", height = height, shrink = false,
	}
	table.insert(row, graph_cell(commit, index, height))
	for _, ref in (commit.refs or {}) do
		table.insert(row, ref_pill(ref))
	end
	table.insert(row, ui.row { grow = true, ui.text { commit.subject or commit.sha or "", truncate = true } })
	table.insert(row, ui.text { commit.short or "", size = "small", tone = "muted" })
	if commit.author then
		table.insert(row, ui.text { commit.author, size = "small", tone = "muted", truncate = true })
	end
	return row
end

return component {
	title = "Commit Graph",
	category = "Sheprd",
	icon = "git-commit-horizontal",
	description = "A checkout's history as compact rows: a lane, its refs, the subject, the short hash and the author.",
	when = "For the Details pane's History list over a checkout's git log.",
	props = {
		commits = "the `git log` entries: `sha`, `short`, `parents`, `author`, `subject`, `refs`, `tags`",
		compact = "keep the rows tight, as the Details pane does",
		row_height = "the height of one row in pixels (default 22)",
	},
	example = { commits = {}, row_height = 22 },

	build = function(props: Props)
		local height = tonumber(props.row_height) or if props.compact then 20 else 24
		local rows = {}
		for index, commit in (props.commits or {}) do
			table.insert(rows, commit_row(commit, index - 1, height))
		end
		if #rows == 0 then
			return ui.text { "No commits", tone = "muted" }
		end
		return ui.column { class = "commit-graph", gap = "none", grow = true, table.unpack(rows) }
	end,
}
