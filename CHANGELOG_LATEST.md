# HireCraft v0.2.1

**Pre-release**, because it has 6 automated tests, below our floor of 20, and the README has no Implemented / Partial / Planned feature matrix yet.

## New in 0.2.1

- Fixed: The programs start on a Windows without the Visual C++ runtime. Before, they needed `VCRUNTIME140.dll` and did not start on a fresh Windows.
- Fixed: No black console window beside the app.
- Shared window library updated to craft-biz v0.3.13: clickable groups in the side bar, warning and error text that is readable on every skin, and AI keys kept in the system credential store instead of a plain text file.
- HireCraft uses the shared craft window: side bar with board and candidate table, menus, Help Center, command palette, skins and a chat; hiring from the chat waits for your confirmation. `--classic` opens the earlier window.
- MCP server: all nine tools are listed with their arguments. Before, two were listed, and a call to an unknown tool reported success.

## New in 0.2.0

- Fixed: headings in the standalone window showed as empty boxes, because the window never loaded the shared fonts.
- Fixed: the standalone window never painted its background, so light mode showed dark text on black.
- Fixed: the MCP server reported version 0.1.0 whatever the real version was.
- Run hiring from the window: a drag-and-drop recruiting board, key figures and a labelled demo desk.
- Loading the demo data twice no longer creates duplicates.
- The window follows the English / Deutsch switch.
- MCP server: the protocol version is negotiated with the client instead of being hardcoded, so clients on an older protocol can connect.
- Shared window library updated to craft-biz v0.3.7.
- Uses the shared craft bus folder, so events from the other crafts arrive.
- MIT and Apache-2.0 licence files; the source builds from a fresh clone, without a craft-biz checkout beside it.
- Installer: asks you to close a running app before installing or uninstalling.

## Downloads (Windows x64)

- `hirecraft-0.2.1-setup.exe`: installer for your user account, no admin rights needed.
- `hirecraft-app.exe`: the desktop window.
- `hirecraft.exe`: command line and MCP server.
- `hirecraft-v0.2.1.mcpb`: extension for Claude Desktop.
- `hirecraft-0.2.1-windows-x64-portable.zip`: the same programs in one folder.
- `SHA256SUMS.txt`: checksums.

The files are not code-signed. If Windows SmartScreen warns, choose More info > Run anyway.
