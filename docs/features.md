# 100 TermWiz features

This is a walkthrough of v0.1.1, grouped by task. Open Commands with Ctrl+Shift+P or Command+Shift+P. Use Settings for persistent preferences. Availability depends on installed executables, font coverage and the modes requested by each program. The [release notes](releases/0.1.1.md) describe what was exercised.

## Shells and profiles

1. Detect Windows PowerShell, PowerShell on PATH, Git Bash and Command Prompt
2. Discover registered WSL distributions without starting them
3. Honor the Unix login shell and scan /etc/shells
4. Find common alternative shells and language REPLs on PATH
5. Rescan profiles while the app stays open
6. Launch a custom executable by absolute path
7. Pass each argument separately, including spaces
8. Set a starting directory per profile
9. Set profile-specific environment variables
10. Duplicate a detected profile for editing
11. Pick the default shell for new tabs
12. Choose a profile-specific tab and cursor accent
13. Launch from a directory argument
14. Select a profile by name from the command line
15. List available profiles from the command line

## Workspace

16. Open independent windows
17. Run multiple live tabs
18. Duplicate a tab’s shell layout with fresh processes
19. Rename a tab by double-clicking
20. Color-code tabs
21. Reorder tabs by dragging or keyboard
22. Pin a tab against bulk close
23. Open a tab context menu
24. Close a tab with the middle mouse button
25. Close the other unpinned tabs
26. Reopen recently closed tab layouts
27. Cycle tabs or jump to tabs 1–9 by number
28. See activity on unfocused tabs
29. Split right or below
30. Mix profiles within a tab
31. Arrange up to four sessions in a grid
32. Drag the main divider to resize panes
33. Equalize pane sizes
34. Rotate the split orientation
35. Cycle pane focus
36. Zoom a single pane and restore its neighbors
37. Dim inactive panes by a configurable amount
38. Save named workspaces
39. Reopen a workspace without replaying commands
40. Restart a shell in place
41. Optionally close the active pane on clean exit

## Terminal and input

42. Use native PTYs on Unix and ConPTY on Windows
43. Propagate pane size changes to programs
44. Render standard, bright and 256-color ANSI output
45. Render 24-bit RGB output
46. Display bold, dim, inverse, underline and strikeout attributes
47. Account for double-width cells and combining marks within available fonts
48. Switch to and from full-screen alternate buffers
49. Respond to terminal cursor and size queries
50. Handle application cursor mode
51. Send Ctrl+C, Ctrl+D, function keys and modified navigation sequences
52. Report focus changes when requested
53. Forward SGR mouse clicks, drag and wheel events to terminal applications
54. Override mouse reporting with Shift
55. Handle bracketed paste mode
56. Confirm multiline, unusually large and control-character pastes by default
57. Strip embedded escape and control bytes from pasted input
58. Block OSC 52 clipboard reads and writes
59. Lock keyboard input on a pane
60. Confirm closing live programs by default
61. Insert dropped paths after confirmation
62. Save reusable snippets and insert them through the paste guard
63. Show a visual bell
64. Optionally use filtered shell titles

## Finding and reusing output

65. Search scrollback in both directions with case and whole-word filters
66. Search with regular expressions
67. Quick-copy recognized URLs, paths, email addresses, IPv4 addresses and hashes
68. Copy OSC 8 hyperlink targets with Ctrl-click without opening them
69. Select by dragging
70. Select words by double-clicking and lines by triple-clicking
71. Select a rectangular block with Alt-drag
72. Select all retained output
73. Optionally copy on selection
74. Choose right-click paste or a context menu
75. Copy the visible screen or entire retained buffer
76. Save a plain-text transcript on demand
77. Bookmark the viewport and return within retained history
78. Adjust scrollback up to 100,000 lines
79. Tune wheel speed
80. Drag a scrollbar or hide it
81. Control whether typing returns to the bottom
82. Navigate history with Shift+Page Up, Page Down, Home and End
83. Clear scrollback independently of the visible screen
84. Reset terminal state without restarting the shell

## Appearance and controls

85. Open a searchable command palette with keyboard navigation
86. Remap command shortcuts under a common modifier prefix
87. Search settings pages by keyword
88. Preview eight built-in terminal themes
89. Edit all 16 ANSI swatches plus background, text, cursor and selection
90. Follow the shared Wiz palette, light mode, contrast, corner shape and border thickness in Settings → Window
91. Load a local TTF or OTF
92. Adjust text size, line height and padding
93. Zoom text from the keyboard or with Ctrl+wheel
94. Choose block, bar or underline cursors and control blinking
95. Hide chrome in focus mode
96. Toggle full screen
97. Keep the window above others
98. Set initial window dimensions and maximization
99. Show or hide the status bar with grid size, process ID, session duration and local clock
100. Reset preferences while keeping profiles, snippets and layouts

## Research and design choices

- [Windows Terminal](https://learn.microsoft.com/windows/terminal/install) inspired the profile picker, WSL discovery, tab and pane model and palette. Its [action catalog](https://learn.microsoft.com/windows/terminal/customize-settings/actions) informed the shortcut editor.
- [iTerm2](https://iterm2.com/3.3/features.html) inspired inactive-pane dimming and searchable history.
- [WezTerm Quick Select](https://wezterm.org/quickselect.html) suggested fast capture of useful tokens. TermWiz offers a filterable list and copies the selected value.
- [kitty](https://sw.kovidgoyal.net/kitty/overview) inspired full-buffer export and scrollback tools.
- [Ghostty](https://ghostty.org/docs/features) informed native window, tab and split behavior.
- [Alacritty](https://docs.rs/alacritty_terminal/0.26.0/alacritty_terminal/) provides the VT state machine and grid. [portable-pty](https://docs.rs/portable-pty/0.9.0/portable_pty/) provides platform terminals.

Future candidates include a drop-down global hotkey, inline images, ligatures, shell-integration command marks and remote session persistence. These are outside this release.
