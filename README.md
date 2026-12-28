# Multiple Claude Desktop accounts on one Mac

**Stop signing out of Claude every time you switch between work, personal and client accounts.**

[![Watch the 1-minute demo: two Claude accounts on one Mac, and a notification that opens the right one](docs/demo-video.jpg)](https://www.youtube.com/watch?v=TXxQ17E2irs)

Claude Desktop signs in to one account at a time. `claude-desktop-twins` (command `cdt`)
turns each Claude account into its own Mac app, so they all stay signed in side by side.

- Each account has its own Dock icon, Cmd-Tab entry and notifications.
- Click a notification and the account that sent it opens.
- Switch with Cmd-Tab, the Dock, Spotlight or `cdt open`.
- Free and open source (MIT). The CLI makes no network calls.

**Two ways to use it:** the free CLI below, or [Premium](#premium), a menu bar app that
adds one-click switching, limits left per account and one-button updates.
[Compare them](#free-or-premium).

🇻🇳 **Tiếng Việt:** dùng nhiều tài khoản Claude Desktop cùng lúc trên một máy Mac, không
cần đăng xuất. Xem [hướng dẫn tiếng Việt](#hướng-dẫn-tiếng-việt).

[![Release](https://img.shields.io/github/v/release/dakiquang/claude-desktop-twins)](https://github.com/dakiquang/claude-desktop-twins/releases)
[![CI](https://github.com/dakiquang/claude-desktop-twins/actions/workflows/ci.yml/badge.svg)](https://github.com/dakiquang/claude-desktop-twins/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE)
![macOS 12+](https://img.shields.io/badge/macOS-12%2B-lightgrey)
[![Homebrew](https://img.shields.io/badge/brew-dakiquang%2Ftap-orange)](https://github.com/dakiquang/homebrew-tap)

## Quick start

```bash
brew install dakiquang/tap/claude-desktop-twins
cdt add work@example.com
cdt add personal@example.com
cdt open work
```

Each `cdt add` creates an app in `~/Applications/Claude Desktop Twins/` and asks macOS
for notification permission. Open each app once and sign in to its account.

![cdt add creates one app per account and asks macOS for notification permission](docs/screenshots/add.png)

Requirements: macOS 12 or later, Claude Desktop in `/Applications`, and the Xcode
Command Line Tools (`xcode-select --install`) to build a small helper.

Install steps, common commands and known limitations:
[free CLI for multiple Claude accounts](https://claudedesktoptwins.com/free-cli/?utm_source=readme).

Unofficial. Not affiliated with Anthropic. Tested with Claude Desktop 18.35363.0 on macOS
26.5 (Apple silicon), December 2026.

If this saved you from signing out of Claude every time you switch accounts, a star on this repo helps other people find it. I made it as an unofficial tool, so there is no marketing behind it.

## Why Claude Desktop needs this

Claude Desktop signs in to one account at a time. To use another account you sign out
and sign in again.

You can start a second copy on another data folder with `--user-data-dir`. But every
copy keeps the same app identity, so macOS treats them as one app. They share one Dock
icon and one notification setting, and a notification click opens whichever copy macOS
picks, not the one that sent it.

`claude-desktop-twins` gives each account its own app identity, so macOS keeps them
apart. Every way to run several accounts, free ones first:
[multiple Claude Desktop accounts on one Mac](https://claudedesktoptwins.com/multiple-claude-desktop/?utm_source=readme).

## Free or Premium?

Both use the same per-account apps. Premium is a menu bar app on top of the CLI; it does
not replace it, and nothing in the CLI depends on it.

| | Free CLI | Premium |
|---|---|---|
| Price | Free, MIT | $9.99 once, up to 3 Macs |
| One app per account, own Dock icon and notifications | Yes | Yes |
| Open an account | Terminal (`cdt open`), Dock, Spotlight | Also the menu bar, or ⌥1…⌥9 from anywhere |
| Tell accounts apart | Set your own `.icns` with `cdt icon set` | Pick a colour; the icon gets that colour and the account's letter |
| After a Claude Desktop update | `cdt rebuild` each account, by hand | Accounts update on their own; one running a Claude Code session waits for you (or press **Update all**) |
| 5-hour and weekly limit left | No | Yes, per account, with alerts at percentages you choose (opt-in, needs Claude Code signed in with a Claude plan, not an API key) |
| Claude Code needs a new sign-in | You see it when a session fails | A notification that names the account; click it to open that account |
| Claude Code tokens and estimated cost | No | Today and the last 7 days, per account |
| Claude Code sessions | List them with `cdt sessions list` | Copy between accounts, with a backup first |
| Add, remove and check accounts | Terminal (`cdt add`, `cdt doctor`) | A window with health checks and fixes |
| macOS | 12 or later | 13 or later |
| Network | None | Licence and app-update checks; limit refreshes (opt-in) run your own Claude Code, which sends one small request |

**Switch accounts now and then? The free CLI is enough.**

**Work in three or four accounts every day? Premium adds the menu bar, shortcuts and limits per account.**

## Premium

![Claude Desktop Twins Premium: the menu bar lists three example accounts with the 5-hour and weekly limit left and a shortcut each; the Dock shows Claude and three account copies with a teal W, a purple P and an orange C](docs/screenshots/premium-menu-dock.jpg)

<sub>The menu is the real app with example accounts. The Dock is drawn to show how the icons look.</sub>

Claude Desktop Twins Premium puts every account in the menu bar:

- Open any account with one click, or ⌥1…⌥9 from any app.
- See each account's 5-hour and weekly limit left. Opt-in: it is read from Claude Code on
  your Mac, so the account must be signed in to Claude Code with a Claude plan, and each refresh sends one
  tiny request through your own Claude Code, which uses a little of the limit.
- Get an alert when an account reaches a percentage of a limit you choose.
- Get a notification when Claude Code in an open account needs a new sign-in; click it to
  open that account.
- Drag accounts into the order you want. Shortcuts stay with their accounts.
- Give each account a colour. Its Dock icon, Cmd-Tab entry and notifications get that
  colour and its letter.
- Press **Update all** after a Claude update. It asks before it stops a running Claude
  Code session.
- See Claude Code tokens and an estimated cost per account for today and the last 7 days,
  plus a 5-hour activity block, all counted on your Mac from your transcripts.
- Copy Claude Code sessions between accounts. It backs up first, overwrites nothing and
  keeps archived sessions archived.
- Add, remove and fix accounts from a window, without the terminal.

It works on the accounts you already made with `cdt`.

**$9.99 once** (regular price; the site shows any current offer), no subscription. Up to
3 Macs, a 5-day free trial and a 14-day refund. macOS 13 or later.

**[Try Premium free for 5 days →](https://claudedesktoptwins.com/?utm_source=readme)**

No telemetry, and it reads no claude.ai tokens. Sign-in alerts look for sign-in lines in the
log Claude keeps on your Mac; nothing from it is saved or sent, and you can turn them off. It goes online to check your licence
(activation sends the key and a Mac label: model and a short random id) and to check for
app updates. Limit refreshes, when you turn them on, go through your own Claude Code.

Already using `cdt sessions copy` from v0.1.0? That version keeps working; it stays
available under the MIT licence.

## Usage

### Open and list accounts

```bash
cdt open work        # open it, or bring it forward if it already runs
cdt                  # pick an account from a menu
cdt list             # accounts, running state, versions
cdt doctor           # check everything
```

The apps also work from the Dock and Spotlight.

![cdt list shows each account, whether it runs, and whether its clone is current](docs/screenshots/list.png)

`cdt doctor` checks Claude.app, the helper, and each account's signature, version,
update block, notification permission and running state:

![cdt doctor output for two accounts](docs/screenshots/doctor.png)

### After a Claude Desktop update

Open the original Claude.app once so it installs the update. Then rebuild each account
that `cdt list` marks as stale:

```bash
cdt rebuild work@example.com
```

### See Claude Code sessions per account

`default` is plain Claude.app. `default` and `premium` are reserved and cannot be
account names.

```bash
cdt sessions list default
cdt sessions list work --json
```

![cdt sessions list for plain Claude.app](docs/screenshots/sessions.png)

Copying sessions from one account to another is part of [Premium](#premium). How it works,
and what you can do for free:
[transfer Claude Code sessions to another account](https://claudedesktoptwins.com/move-claude-code-sessions-between-accounts/?utm_source=readme).

### Claude Code sessions can message each other

Code tab sessions in different accounts can ask each other questions and hand work over.
Accounts share `~/.claude` by default, and Claude Code's own session list lives there.
Ask in plain words, using the session's name from the Code tab:

> Ask the session "Fix login" what is left to do, and tell me its answer.

This is Claude Code's own
[cross-session messaging](https://code.claude.com/docs/en/cross-session-messaging) (2.1.224
or later). Tested on 28 December 2026 between two accounts made with this tool, with Claude
Code 2.1.354 and 2.1.355: the message arrived and the reply came back. Both sessions must be
running, and the other one may ask you to approve the message first. A delivered message
counts toward usage like a prompt you type. An account with its own Claude Code folder keeps
its own list of running sessions; we have tested only accounts that share one. See
[Limits](#limits).

An optional Claude Code plugin gives Claude the steps for a careful hand-over:

```
/plugin marketplace add dakiquang/claude-desktop-twins
/plugin install twins-handoff@claude-desktop-twins
```

It refuses to move work because an account has reached a usage limit.

### Import an existing profile

Adopt a data folder made by another launcher or by hand. The data folder of plain
Claude.app cannot be imported: add an account instead.

```bash
cdt import ~/Library/Application\ Support/SomeOtherLauncher/work --as work@example.com
```

### Give an account its own icon

```bash
cdt icon set work@example.com ~/Pictures/work.icns   # shown in the Dock and Cmd-Tab
cdt icon reset work@example.com                      # back to Claude's icon
```

The account must not be running. The icon is kept across rebuilds. Both commands also
restart macOS's notification services for your user, so notification banners pick up the
new icon; they start again on their own within a second.

### Use from scripts

`cdt list --json`, `cdt doctor --json` and `cdt sessions list <account> --json` print
JSON with a `schema` number, for scripts and other tools.

### Remove accounts or uninstall

```bash
cdt remove personal@example.com             # keeps its data folder
cdt remove personal@example.com --purge     # also moves the data folder to the Trash
cdt uninstall                               # all apps, the helper and the registry
cdt uninstall --purge-data                  # also data folders and session backups
brew uninstall claude-desktop-twins
```

Commands that change or delete things (`rebuild`, `remove`, `icon`) need the full
account name. `open` and `sessions list` accept part of it.

## How it works

`cdt add` makes an APFS clone of `/Applications/Claude.app`. The clone shares disk
blocks with the original, so it takes almost no extra space. Then it changes a few
things in the copy:

- a bundle id of its own, `local.claude-desktop-twins.<account>`, and a display name;
- a small launcher that starts Claude with `--user-data-dir` pointing at the account's
  folder under `~/Library/Application Support/claude-desktop-twins/profiles/`;
- an ad-hoc signature whose signing identifier equals the new bundle id, which macOS
  requires before it lets an app post notifications;
- Claude's own "Block auto-updates" setting, written to the account's
  `<data folder>-3p/configLibrary/` and nowhere else, so the copy never replaces itself
  while the original Claude.app keeps updating. If that folder already exists (it can
  hold a third-party inference setup), it is left alone and `cdt doctor` says so;
- a helper, `cdt-helper`, that asks macOS for notification permission on the app's
  behalf (Claude never asks by itself) and brings a running account forward without
  needing Automation permission.

The `claude://` link handler and Anthropic's provisioning profile are removed from the
copy. No Anthropic file is shipped with this tool: every clone is made on your Mac from
the Claude.app you installed.

`cdt open` never starts a second instance on a data folder that is in use. It looks for
a running Claude process on that folder and brings it forward instead.

## Keep permissions across rebuilds

macOS ties Accessibility and Screen Recording grants (computer use) to an app's signature.
An ad-hoc signature changes on every rebuild; a certificate's does not. Create a self-signed
code-signing certificate once, named `Claude Desktop Twins Signing`, in your login
keychain (Keychain Access > Certificate Assistant > Create a Certificate, Certificate
Type: Code Signing). Every later `cdt add` and `cdt rebuild` finds it by name and signs
with it. To use another certificate, set `CDT_SIGN_IDENTITY` to its name or SHA-1 hash.

After the first rebuild with the certificate, grant the permissions once more. From then
on they survive rebuilds. The certificate does not stop the keychain prompt: without an
Apple Team ID, macOS still asks for keychain access after each rebuild.

## Let another tool decide when an account opens

A tool that manages accounts through `cdt` can install a launch gate: its own program,
asked each time an account is opened from the Dock, Finder or Spotlight. Set
`CDT_LAUNCH_GATE` to the program's absolute path when adding the account, and again on
every rebuild:

```bash
CDT_LAUNCH_GATE="$HOME/bin/my-gate" cdt add work@example.com
```

The program gets the account's slug as its only argument and should answer quickly,
because Claude starts after it. Exit code 10 keeps the account closed. Any other result
opens it, and so does a missing or broken program. There is no timeout: while the
program runs, the account waits. The gate is off unless the variable is set, and it
never blocks you: `cdt open <account>` skips it, also when the program hangs (it is then
ended, so keep long work out of it), and `cdt rebuild` or `cdt icon` without the
variable removes it from the app.

## Limits

- Passkeys and the Secure Enclave device key do not work in the clones. They are tied
  to Anthropic's signature, which the clone no longer has.
- macOS asks for keychain access again after each rebuild, because the signature
  changes.
- By default each clone is signed ad hoc, so Accessibility and Screen Recording grants
  (computer use) stop applying after a rebuild even though System Settings still shows
  them on. To keep them, sign with your own certificate: see
  [Keep permissions across rebuilds](#keep-permissions-across-rebuilds).
- Clones do not update themselves. Open the original Claude.app to update it, then run
  `cdt rebuild <account>` for each account `cdt list` marks as stale. A stale account
  keeps working on its older version until you rebuild it.
- The Code tab in every account shares `~/.claude`, `~/.claude.json` and the Claude
  Code keychain item. Settings, skills and transcripts are shared, and some account
  details from one account can show up in another. An account can have its own Claude
  Code folder instead: put its path under `CodeConfigDir` in the account's file in
  `~/Library/Application Support/claude-desktop-twins/accounts/` and run
  `cdt rebuild <account>`. The clone then starts with `CLAUDE_CONFIG_DIR` set to it, and
  Claude Code keeps a separate keychain item for that folder.
- If two accounts run Code tab sessions with worktrees in the same repository, each
  Claude Desktop instance can remove the other's worktree once it has sat unchanged for
  24 hours, uncommitted changes included. This is a Claude Desktop bug that hits any two
  instances started with `--user-data-dir`
  ([anthropics/claude-code#104732](https://github.com/anthropics/claude-code/issues/104732)).
  The issue suggests setting `"ccWorktreeReapAfterHours": 8760` under `preferences` in each
  account's `claude_desktop_config.json` (in its data folder) while that account is closed.
  Not tested with these clones yet. Committing or backing up protects the work; a separate
  checkout of the repository per account avoids the cleanup conflict.
- The clones have no `claude://` link handler, so a link that ends in "Open Claude" goes to
  the original Claude.app, not to a clone. A sign-in that finishes that way does not reach
  the clone. Which sign-in methods finish inside the clone's own window is not checked yet;
  please open an issue if one fails for you.
- macOS only.

If Claude Desktop ships its own multi-account support, `cdt doctor` will say so, and
you may not need this tool any more.

## Alternatives

Other free tools clone Claude.app too, but keep Anthropic's bundle id and signature, for
example [claude-desktop-profiles](https://github.com/odahcam/claude-desktop-profiles)
and [claude-multiprofile](https://github.com/jmdarre-v/claude-multiprofile). The table
compares the two designs; the right-hand column comes from those projects' READMEs, not
from testing them.

| | claude-desktop-twins | Clones that keep Claude's identity |
|---|---|---|
| Notification click opens the right account | Yes | Not by design: every copy is the same app to macOS |
| Notification settings per account | Yes | Shared |
| Own Dock icon and Cmd-Tab entry | Yes | Yes, as separate copies, often with tinted icons |
| Picks up Claude updates | Run `cdt rebuild <account>` after each update | Automatically (self-update, or a rebuild at launch) |
| Passkeys and device key | No | Yes |
| Runtime | Bash, plus a small Swift helper built on your Mac | Swift app, or Node.js CLI |

Both approaches are valid. This one picks correct notifications over automatic updates.

### Other tools

What each does well and what it costs you, from each project's own page (read on 20 and
28 December 2026), not from running them:

| Tool | Good for | Know before you choose |
|---|---|---|
| **claude-desktop-twins** (this one) | An app per account: own Dock icon, notifications that open the right account | Rebuild by hand after Claude updates (Premium does it for you); no passkeys; limits per account are in the paid app |
| [claude-multi-desktop](https://github.com/jackson-cmd/claude-multi-desktop) | Free menu bar app with usage per account; never copies or re-signs Claude.app | The Dock shows the normal Claude icon for every account; live usage reads each account's saved sign-in |
| [claude-multiprofile](https://github.com/jmdarre-v/claude-multiprofile) | Claude Code profiles too, also on Linux | Every copy keeps Claude's bundle id |
| [claude-desktop-profiles](https://github.com/odahcam/claude-desktop-profiles) | Copies that keep Anthropic's signature | Every copy keeps Claude's bundle id |

More tools and every field: [comparison](https://claudedesktoptwins.com/compare/?utm_source=readme).

## FAQ

### How do I use two Claude accounts on one Mac at the same time?

Install the tool, then run `cdt add` once per account, for example
`cdt add work@example.com` and `cdt add personal@example.com`. Each account gets its own
app in `~/Applications/Claude Desktop Twins/`. Open both and sign in once in each.
Step by step: [two Claude accounts on one Mac](https://claudedesktoptwins.com/two-claude-accounts-on-mac/?utm_source=readme).

### Can I switch Claude Desktop accounts without signing out?

Yes. Every account stays signed in inside its own app, so you switch with Cmd-Tab, the
Dock, Spotlight, `cdt open <account>` or the `cdt` menu.

### Do notifications go to the right account?

Yes. Each app has its own bundle id, so macOS shows which account a notification came
from, and clicking it opens that account. You can turn notifications on or off per
account in System Settings.

### Does it change my Claude.app?

No. `/Applications/Claude.app` is never modified and keeps updating itself. The
per-account apps are copies made on your Mac. No Anthropic file is shipped with this
tool.

### Are my accounts kept separate?

Each account has its own data folder, so sign-ins, cookies and chats stay apart. The
Code tab is the exception: all accounts share `~/.claude` (settings, skills and
transcripts) unless an account has its own Claude Code folder. See [Limits](#limits).

### What happens when Claude Desktop updates?

Open the original Claude.app so it installs the update, then run
`cdt rebuild <account>` for each account that `cdt list` marks as stale. Until then the
account keeps working on its older version.

### Can I use two Claude Code accounts in the terminal?

Yes, without this tool, for Claude plan sign-ins. Point each terminal at its own folder
with `CLAUDE_CONFIG_DIR`, for example `CLAUDE_CONFIG_DIR="$HOME/.claude-work" claude`, and
sign in once in each. If `ANTHROPIC_API_KEY` is set in your shell, every folder uses that
key once you approve it. Two Claude Console sign-ins without an API key do not separate
by folder. Details:
[Claude Code with multiple accounts](https://claudedesktoptwins.com/claude-code-multiple-accounts/?utm_source=readme).

### Are multiple Claude accounts allowed?

The terms I read set no number of accounts per person, and one phone number can verify
at most three. They bar sharing an account, making accounts to avoid detection or get
around a ban, and bypassing restrictions in Anthropic's products. I read a usage limit as
one of those restrictions, so this tool never switches account when a limit is reached.
Anthropic decides how its terms apply, and this is not legal advice. The quotes and links
are on the site:
[are multiple Claude accounts allowed](https://claudedesktoptwins.com/are-multiple-claude-accounts-allowed/?utm_source=readme).

### Does it work on Windows or Linux?

No. It relies on macOS app bundles, code signing and APFS clones.

## Hướng dẫn tiếng Việt

**Chạy nhiều tài khoản Claude Desktop trên một máy Mac**, ví dụ tài khoản công ty và tài
khoản cá nhân, mở cùng lúc mà không phải đăng xuất rồi đăng nhập lại. Mỗi tài khoản trở
thành một app riêng, có icon riêng trên Dock, mục riêng trong Cmd-Tab và thông báo riêng.
Bấm vào thông báo là mở đúng tài khoản đã gửi nó.

### Cài đặt và dùng nhanh

```bash
brew install dakiquang/tap/claude-desktop-twins
cdt add work@example.com
cdt add personal@example.com
cdt open work
```

Mỗi lệnh `cdt add` tạo một app trong `~/Applications/Claude Desktop Twins/` và xin quyền
gửi thông báo (chọn Allow). Mở từng app một lần và đăng nhập đúng tài khoản. Cần macOS 12
trở lên, Claude Desktop trong `/Applications` và Xcode Command Line Tools
(`xcode-select --install`).

**Bản miễn phí hay Premium?** CLI miễn phí (MIT) là đủ nếu bạn thỉnh thoảng mới đổi tài
khoản. [Premium](#premium) ($9.99 một lần, dùng thử 5 ngày) là app trên menu bar: mở tài
khoản bằng một cú bấm hoặc ⌥1…⌥9, xem limit 5 giờ và tuần còn lại, cập nhật tất cả bằng
một nút, tô màu icon từng tài khoản và chép session Claude Code giữa các tài khoản. Xem
[bảng so sánh](#free-or-premium).

### Câu hỏi thường gặp

**Làm sao dùng 2 tài khoản Claude trên 1 máy Mac cùng lúc?**
Chạy `cdt add` cho từng tài khoản. Mỗi tài khoản có app riêng; mở cả hai và đăng nhập một
lần ở mỗi app.

**Có đổi tài khoản Claude mà không cần đăng xuất không?**
Có. Mỗi tài khoản luôn đăng nhập trong app của nó, bạn chuyển qua lại bằng Cmd-Tab,
Dock, Spotlight hoặc `cdt open <tài khoản>`.

**Có sửa Claude.app gốc không?**
Không. Claude.app gốc giữ nguyên và vẫn tự cập nhật. Các app theo tài khoản là bản sao tạo
ngay trên máy bạn.

**Khi Claude Desktop cập nhật thì làm gì?**
Mở Claude.app gốc một lần để nó cập nhật, rồi chạy `cdt rebuild <tài khoản>` cho từng tài
khoản mà `cdt list` báo là cũ (stale).

**Dữ liệu các tài khoản có tách riêng không?**
Có: đăng nhập, cookie và lịch sử chat nằm ở thư mục riêng của từng tài khoản. Riêng tab
Code dùng chung `~/.claude` (cài đặt, skill, transcript), trừ khi tài khoản có thư mục Claude
Code riêng (`CodeConfigDir`). Xem mục [Limits](#limits).

**Có chạy trên Windows hay Linux không?**
Không, chỉ macOS.

Thấy hữu ích thì bấm ⭐ cho repo để người khác dễ tìm thấy, hoặc [mời mình một ly cà phê](#-found-it-useful-buy-me-a-coffee) qua MoMo,
VietQR hoặc PayPal nhé.

## ☕ Found it useful? Buy me a coffee

If this tool saves you from signing in and out every day, a coffee keeps it maintained.
Any amount helps. More options on the [donate page](https://dakiquang.github.io/donate/).

| MoMo · VietQR | PayPal |
|:---:|:---:|
| <img src="https://dakiquang.github.io/donate/images/qr-momo.png" width="180" alt="MoMo and VietQR code"> | <img src="https://dakiquang.github.io/donate/images/qr-paypal.png" width="180" alt="PayPal QR code"> |
| [![Mở MoMo](https://img.shields.io/badge/M%E1%BB%9F%20MoMo-%E2%86%92-A50064?style=for-the-badge)](https://me.momo.vn/dakiquang) | [![Open PayPal](https://img.shields.io/badge/Open%20PayPal-%E2%86%92-0070BA?style=for-the-badge&logo=paypal&logoColor=white)](https://paypal.me/dakiquang) |

## Contributing and support

Bug reports and pull requests are welcome in
[Issues](https://github.com/dakiquang/claude-desktop-twins/issues). Report security
issues privately as described in [SECURITY.md](SECURITY.md). If the tool helps you, you
can also [buy me a coffee](https://dakiquang.github.io/donate/).

## Disclaimer

Unofficial personal project, not affiliated with or endorsed by Anthropic. "Claude" is
used only to describe what the tool works with. It is not connected to any company or
employer, and comes with no promise of support. Use it at your own risk.

## License

MIT. See [LICENSE](LICENSE). Made by [Quang Dang (@dakiquang)](https://github.com/dakiquang).
