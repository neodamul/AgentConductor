# Team briefing Markdown

Source: [GitHub #1118](https://github.com/neodamul/AgentConductor/issues/1118).

Both Workspace and Room use the same read-only briefing. Format current work,
last activity, memory summary, attention, and next action with the existing
native Markdown viewer. Keep states, timestamps, and source labels as plain
text. A string larger than the renderer's request limit stays literal, and
unsafe HTML stays text. Long code scrolls within its block. The browser
regression exercises both entry points in light and dark at 840 and 1280 pixels.
