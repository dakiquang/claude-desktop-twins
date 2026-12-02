# Claude Code per account: CLAUDE_CONFIG_DIR at launch

Tested 2/12/2026 on Claude Desktop 18.19841.1 (macOS, Apple silicon), with a throwaway
copy made by `cdt add spike`. Nothing in the app bundle was changed; the copy was opened
with the variable set from outside:

```bash
open -n -a "$HOME/Applications/Claude Desktop Twins/Claude · spike.app" \
  --env CLAUDE_CONFIG_DIR="$HOME/.claude-spike"
```

Then a Code tab session ran one prompt in a scratch git folder.

| Check | Result |
|---|---|
| Transcript location | Written to `~/.claude-spike/projects/-private-tmp-spike-repo/`. The folder appeared only in `~/.claude-spike/.claude.json`, not in `~/.claude`. |
| `~/.claude` | No transcript for the scratch folder in `~/.claude/projects`. |
| Keychain | Claude Code used its own item, `Claude Code-credentials-a5cbd866`. The suffix is the first 8 hex digits of the SHA-256 of the config dir path, so each config dir gets its own item. |
| Child processes | All 11 processes of the copy (app, Electron helpers, Claude Code) carried `CLAUDE_CONFIG_DIR`. |
| Sign-in | The Code tab ran under the copy's account with no extra Claude Code login. |

What this means:

- Setting `CLAUDE_CONFIG_DIR` when the copy starts is enough to give its Code tab its own
  settings, transcripts and keychain item.
- `open --env` only applies when the copy is not already running. A launcher that sets the
  variable needs to handle a copy that is already open.
- Not checked in this run: whether skills, MCP servers and settings in `~/.claude` still
  load once the variable points elsewhere. Expect them not to, so a launcher should copy
  or link what the user wants in every account.

To read the keychain item name for a config dir without its secret:

```bash
printf '%s' "$HOME/.claude-spike" | shasum -a 256 | cut -c1-8
```
