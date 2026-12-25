# shellcheck shell=bash
# Build, refresh and delete a per-account clone of Claude.app.
#
# A clone is an APFS copy of Claude.app with its own bundle id. Only the main
# executable, the launcher, the helper and the outer seal are re-signed (ad-hoc), so
# the clone shares almost all its blocks with Claude.app. Updates are not touched:
# the clone's ad-hoc signature fails Squirrel's check, so the user updates the
# original Claude.app and then runs `cdt rebuild <account>`.

clone_path() { # slug
  printf '%s/%s.app' "$CDT_APPS_DIR" "$(app_name_for "$(account_label "$1")")"
}

clone_version() { # slug -> Claude version the clone was built from
  plist_get "$(clone_path "$1")/Contents/Info.plist" LocalSourceVersion
}

# Stale = the clone was built from a different Claude.app version than the one
# installed now. Public: the later menu bar app reuses it.
clone_is_stale() { # slug
  local built current
  built="$(clone_version "$1")"
  current="$(claude_version)"
  [ -n "$current" ] && [ "$built" != "$current" ]
}

stale_message() { # slug
  printf 'stale: built for %s, Claude.app is %s. Run: cdt rebuild %s' \
    "$(clone_version "$1")" "$(claude_version)" "$(account_label "$1")"
}

# True when a process runs the clone's own executable. Matches by executable path
# (ps comm), never by command line, so a shell that mentions the path is ignored.
clone_is_running() { # slug
  # shellcheck disable=SC2009 # pgrep -f matches command lines, which is the bug avoided here
  # grep without -q reads all input: with pipefail, an early exit would kill ps with
  # SIGPIPE and make a running account look stopped.
  # LC_ALL: without a UTF-8 locale, as in an app started from the Dock, ps escapes accented
  # letters and the path never matches.
  LC_ALL=en_US.UTF-8 ps -axo comm= | grep -xF "$(clone_path "$1")/Contents/MacOS/Claude" >/dev/null
}

# Path of a usable helper binary: the one Homebrew built, else one built on demand.
helper_path() {
  local root
  root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
  if [ -x "$root/libexec/cdt-helper" ]; then
    echo "$root/libexec/cdt-helper"
  else
    echo "$CDT_BIN_DIR/cdt-helper"
  fi
}

helper_source() {
  printf '%s/helper/cdt-helper.swift' "$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
}

# Build the universal helper once into $CDT_BIN_DIR.
helper_build() {
  local src out tmp
  src="$(helper_source)"
  out="$CDT_BIN_DIR/cdt-helper"
  [ -f "$src" ] || { err "helper source not found: $src"; return 1; }
  command -v swiftc >/dev/null 2>&1 ||
    { err "swiftc not found. Install the Command Line Tools: xcode-select --install"; return 1; }
  mkdir -p "$CDT_BIN_DIR" || return 1
  tmp="$(mktemp -d -t cdt-helper)" || return 1
  info "building cdt-helper (one time)"
  step swiftc -O -target arm64-apple-macos12 -o "$tmp/arm64" "$src" &&
    step swiftc -O -target x86_64-apple-macos12 -o "$tmp/x86_64" "$src" &&
    step lipo -create -output "$out" "$tmp/arm64" "$tmp/x86_64"
  local rc=$?
  rm -rf "$tmp"
  return $rc
}

helper_ensure() {
  local h
  h="$(helper_path)"
  [ -x "$h" ] && return 0
  helper_build
}

# The launch gate: a program named by CDT_LAUNCH_GATE that another tool installs to decide
# whether an account may open. Prints its path, or nothing when no usable gate is set.
launch_gate() {
  case "${CDT_LAUNCH_GATE:-}" in
    "") ;;
    /*) printf '%s\n' "$CDT_LAUNCH_GATE" ;;
    *) warn "CDT_LAUNCH_GATE is not an absolute path, ignored: $CDT_LAUNCH_GATE" ;;
  esac
}

# True when the clone's launcher asks a gate before it starts Claude.
clone_is_gated() { # slug
  grep -q -e "$CDT_SKIP_GATE_FLAG" "$(clone_path "$1")/Contents/MacOS/launcher" 2>/dev/null
}

# Mark an account just registered as gated, when a gate is set. On failure the account is
# unregistered, so nobody gets an account that opens when its gate says it must not.
account_record_gate() { # slug
  [ -n "$(launch_gate)" ] || return 0
  account_set "$1" LaunchGate 1 && return 0
  account_delete "$1"
  err "cannot record the launch gate in the account registry"
  return 1
}

_write_launcher() { # file data_dir [code_config_dir] [gate slug]
  {
    printf '#!/bin/bash\n'
    printf '# Starts this account on its own data dir. exec keeps the PID, so LaunchServices\n'
    printf '# sees the bundle.\n'
    # Only exit code 10 keeps the account closed. A gate that is missing, broken or
    # killed must never lock anyone out, so everything else opens the account.
    # shellcheck disable=SC2016 # the launcher expands these itself
    if [ -n "${4:-}" ]; then
      printf 'if [ "${1:-}" = %s ]; then\n  shift\n' "$CDT_SKIP_GATE_FLAG"
      printf 'elif [ -f %q ] && [ -x %q ]; then\n  %q %q\n' "$4" "$4" "$4" "$5"
      printf '  [ $? -ne 10 ] || exit 0\nfi\n'
    fi
    # An account with its own Claude Code folder (CodeConfigDir) passes it to the Code tab,
    # which hands it to every Claude Code process it starts.
    [ -z "${3:-}" ] || printf 'export CLAUDE_CONFIG_DIR=%q\n' "$3"
    # shellcheck disable=SC2016 # the launcher expands these itself
    printf 'exec "$(dirname "$0")/Claude" --user-data-dir=%q "$@"\n' "$2"
  } > "$1" && chmod +x "$1"
}

_write_entitlements() { # file
  cat > "$1" <<'EOF'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
  <key>com.apple.security.virtualization</key><true/>
</dict></plist>
EOF
}

# Build the clone into a temp path next to the target, verify it, then swap it in.
# A failure at any step leaves the previous clone untouched.
clone_build() { # slug
  local slug="$1" label bid data dst tmp old c ent version helper gate=""
  label="$(account_label "$slug")"
  bid="$(account_bundle_id "$slug")"
  data="$(account_data_dir "$slug")"
  dst="$(clone_path "$slug")"
  # Build artefacts live in a work dir, so no account label can collide with them.
  tmp="$CDT_APPS_DIR/.cdt-work/$slug.building.app"
  old="$CDT_APPS_DIR/.cdt-work/$slug.old.app"

  claude_app_ok || { err "Claude.app not found at $CLAUDE_APP"; return 1; }
  if clone_is_running "$slug"; then
    err "$label is running; quit it first."
    return 1
  fi
  helper_ensure || return 1
  helper="$(helper_path)"
  version="$(claude_version)"

  # An interrupted rebuild can leave the only clone at $old: put it back first.
  if [ -e "$old" ] && [ ! -e "$dst" ]; then
    step mv "$old" "$dst" || return 1
  fi
  # Never recreate a missing imported data dir: that would hide a moved or deleted profile.
  if [ ! -d "$data" ]; then
    case "$data" in
      "$CDT_PROFILES_DIR"/*) ;;
      *) err "data dir not found: $data"; return 1 ;;
    esac
  fi
  mkdir -p "$CDT_APPS_DIR/.cdt-work" "$data" || return 1
  rm -rf "$tmp" "$old"
  step cp -cR "$CLAUDE_APP" "$tmp" || { rm -rf "$tmp"; return 1; }
  c="$tmp/Contents"
  ent="$(mktemp -t cdt-ent)"
  # Both are needed: an account added without a gate never gets one, and a rebuild by the
  # plain CLI gives a gated account an ordinary launcher.
  [ "$(account_get "$slug" LaunchGate 2>/dev/null)" = 1 ] && gate="$(launch_gate)"
  if ! _clone_customize "$c" "$bid" "$label" "$data" "$version" "$helper" "$ent" "$(account_get "$slug" IconFile 2>/dev/null)" "$(account_get "$slug" CodeConfigDir 2>/dev/null)" "$gate" "$slug"; then
    rm -rf "$tmp" "$ent"
    err "build failed; the previous clone (if any) is unchanged."
    return 1
  fi
  rm -f "$ent"

  if [ -e "$dst" ]; then
    "$CDT_LSREGISTER" -u "$dst" >/dev/null 2>&1 || true
    step mv "$dst" "$old" || { rm -rf "$tmp"; return 1; }
  fi
  if ! step mv "$tmp" "$dst"; then
    [ -e "$old" ] && mv "$old" "$dst"
    return 1
  fi
  rm -rf "$old"
  "$CDT_LSREGISTER" -f "$dst" >/dev/null 2>&1 || warn "lsregister could not register $dst"
  account_set "$slug" SourceVersion "$version"
  update_block_apply "$slug"
  info "built: $dst ($bid, Claude $version)"
}

# The codesign identity: CDT_SIGN_IDENTITY as given, else the SHA-1 of the first
# certificate named $CDT_SIGN_DEFAULT_NAME that has not expired, else "-" (ad hoc).
# The hash, not the name: two certificates with that name (one made again after a
# failed first try) make codesign refuse the name as ambiguous. No -v: it drops an
# untrusted self-signed certificate, which is the one the README tells users to make.
# awk reads all input, so pipefail cannot SIGPIPE security on an early match. The name
# goes through ENVIRON, not -v, which would turn a backslash into an escape.
_sign_identity() {
  local hash
  if [ -n "${CDT_SIGN_IDENTITY:-}" ]; then
    printf '%s\n' "$CDT_SIGN_IDENTITY"
    return 0
  fi
  hash="$("$CDT_SECURITY" find-identity -p codesigning 2>/dev/null |
    CDT_SIGN_NAME="\"$CDT_SIGN_DEFAULT_NAME\"" awk '
      BEGIN { name = ENVIRON["CDT_SIGN_NAME"] }
      !found && index($0, name) && !/CSSMERR_TP_CERT_EXPIRED/ && length($2) == 40 && $2 ~ /^[0-9A-F]+$/ { found = $2 }
      END { print found }')" || hash=""
  printf '%s\n' "${hash:--}"
}

_clone_customize() { # contents bundle_id label data_dir version helper entitlements [icon] [code_config_dir] [gate slug]
  local c="$1" bid="$2" label="$3" data="$4" version="$5" helper="$6" ent="$7" icon="${8:-}" code="${9:-}" gate="${10:-}" slug="${11:-}"
  # Identity: own bundle id and name; drop URL schemes so claude:// stays with the
  # original app; the provisioning profile is bound to Anthropic's team id.
  step plutil -replace CFBundleIdentifier -string "$bid" "$c/Info.plist" || return 1
  step plutil -replace CFBundleDisplayName -string "Claude · $label" "$c/Info.plist" || return 1
  plutil -remove CFBundleURLTypes "$c/Info.plist" >/dev/null 2>&1 || true
  rm -f "$c/embedded.provisionprofile"
  step plutil -replace LocalSourceVersion -string "$version" "$c/Info.plist" || return 1
  # Which cdt built this clone, so another tool can tell a clone it can adopt.
  step plutil -replace CDTBuilderVersion -string "$CDT_VERSION" "$c/Info.plist" || return 1

  # A custom icon replaces the one from Assets.car: macOS prefers CFBundleIconName, so
  # drop it and point CFBundleIconFile at our icns. Set before signing.
  if [ -n "$icon" ]; then
    [ -f "$icon" ] || { err "icon file missing: $icon (run: cdt icon reset <account>)"; return 1; }
    step cp "$icon" "$c/Resources/cdt-account.icns" || return 1
    plutil -remove CFBundleIconName "$c/Info.plist" >/dev/null 2>&1 || true
    step plutil -replace CFBundleIconFile -string cdt-account.icns "$c/Info.plist" || return 1
  fi

  step _write_launcher "$c/MacOS/launcher" "$data" "$code" "$gate" "$slug" || return 1
  step plutil -replace CFBundleExecutable -string launcher "$c/Info.plist" || return 1

  # The signing identifier must equal the bundle id: usernotificationsd checks that
  # they match before it lets a process ask for or post notifications. Keep only
  # entitlements that do not need Anthropic's team id; no hardened runtime, so the
  # ad-hoc main binary may load the Anthropic-signed frameworks.
  # CDT_SIGN_IDENTITY, or else a code-signing certificate named $CDT_SIGN_DEFAULT_NAME in
  # the login keychain, gives every rebuild the same designated requirement, so macOS
  # keeps the clone's Accessibility and Screen Recording grants across rebuilds. Ad-hoc
  # ("-") changes the cdhash on each rebuild, and those grants then silently stop
  # applying. The keychain still asks again: with no Team ID it trusts each build's hash.
  local sign
  sign="$(_sign_identity)"
  step _write_entitlements "$ent" || return 1
  step codesign --force --sign "$sign" --identifier "$bid" --entitlements "$ent" "$c/MacOS/Claude" 2>/dev/null || return 1
  step cp "$helper" "$c/MacOS/cdt-helper" || return 1
  step codesign --force --sign "$sign" --identifier "$bid" "$c/MacOS/cdt-helper" 2>/dev/null || return 1
  step codesign --force --sign "$sign" "${c%/Contents}" 2>/dev/null || return 1
  step codesign --verify --strict "${c%/Contents}" || return 1
}

# Unregister and delete the clone. Refuses while the account runs.
clone_remove() { # slug
  local dst
  dst="$(clone_path "$1")"
  if clone_is_running "$1"; then
    err "$(account_label "$1") is running; quit it first."
    return 1
  fi
  [ -e "$dst" ] || return 0
  "$CDT_LSREGISTER" -u "$dst" >/dev/null 2>&1 || true
  rm -rf "$dst" && info "removed: $dst"
}

# Run the clone's helper so macOS asks for notification permission on its behalf.
clone_request_permission() { # slug
  local h rc label
  label="$(account_label "$1")"
  h="$(clone_path "$1")/Contents/MacOS/cdt-helper"
  info "asking macOS for notification permission for $label (click Allow)"
  "$h" >/dev/null 2>&1
  rc=$?
  case $rc in
    0) info "notifications: allowed" ;;
    1) warn "notifications were not allowed for $label. Allow them in System Settings > Notifications, or retry: \"$h\"" ;;
    *) warn "no answer to the notification prompt for $label. Retry: \"$h\"" ;;
  esac
  return 0
}

cmd_add() {
  local label="${1:-}" slug data
  [ -n "$label" ] || die "usage: cdt add <account>"
  label_check "$label" || exit 1
  slug="$(slugify "$label")"
  account_exists "$slug" && die "account '$label' already exists ($slug). See: cdt list"
  data="$CDT_PROFILES_DIR/$slug"
  [ -e "$CDT_APPS_DIR/$(app_name_for "$label").app" ] &&
    die "an app already exists at $CDT_APPS_DIR/$(app_name_for "$label").app"
  mkdir -p "$data" || die "cannot create $data"
  account_create "$slug" "$label" "$data" || die "cannot write the account registry"
  if ! account_record_gate "$slug"; then
    dir_is_empty "$data" && rmdir "$data"
    exit 1
  fi
  if ! clone_build "$slug"; then
    account_delete "$slug"
    dir_is_empty "$data" && rmdir "$data"
    exit 1
  fi
  clone_request_permission "$slug"
  info "open it with: cdt open $label"
}

# macOS keeps each app's notification icon in usernoted and NotificationCenter and does
# not notice a new icns, so banners keep showing the old icon after `cdt icon`. Both
# services restart on their own within a second; restarting them picks up the new icon
# (checked on macOS 26, 27/11/2026: a stale teal badge turned orange-red). Only the
# current user's services are restarted, so a run under sudo leaves other users alone.
_notification_icons_refresh() {
  "$CDT_KILLALL" -u "$(id -un)" usernoted NotificationCenter >/dev/null 2>&1 || true
}

# `cdt icon set <account> <file.icns>` / `cdt icon reset <account>`: give an account's
# app its own Dock and Cmd-Tab icon. The file is copied into the tool's data folder and
# applied on every rebuild.
cmd_icon() {
  local sub="${1:-}" slug file dest
  [ $# -gt 0 ] && shift
  case "$sub" in
    set)
      [ $# -eq 2 ] || die "usage: cdt icon set <account> <file.icns>"
      slug="$(account_resolve_exact "$1")" || exit 1
      file="$2"
      [ -f "$file" ] || die "file not found: $file"
      # Real .icns files start with the magic bytes "icns"; sips trusts the extension.
      [ "$(head -c 4 "$file" 2>/dev/null)" = icns ] || die "not an .icns file: $file"
      clone_is_running "$slug" && die "$(account_label "$slug") is running; quit it first."
      mkdir -p "$CDT_ICONS_DIR" || exit 1
      dest="$CDT_ICONS_DIR/$slug.icns"
      if ! { cp "$file" "$dest.tmp" && mv -f "$dest.tmp" "$dest"; }; then die "cannot copy $file"; fi
      account_set "$slug" IconFile "$dest" || exit 1
      clone_build "$slug" || exit 1
      _notification_icons_refresh
      info "icon set for $(account_label "$slug"); the Dock may need a moment to refresh"
      ;;
    reset)
      [ $# -eq 1 ] || die "usage: cdt icon reset <account>"
      slug="$(account_resolve_exact "$1")" || exit 1
      clone_is_running "$slug" && die "$(account_label "$slug") is running; quit it first."
      plutil -remove IconFile "$(account_file "$slug")" >/dev/null 2>&1 || true
      rm -f "$CDT_ICONS_DIR/$slug.icns"
      clone_build "$slug" || exit 1
      _notification_icons_refresh
      info "icon reset for $(account_label "$slug")"
      ;;
    *) die "usage: cdt icon set <account> <file.icns> | cdt icon reset <account>" ;;
  esac
}

cmd_rebuild() {
  local slug
  [ -n "${1:-}" ] || die "usage: cdt rebuild <account>"
  slug="$(account_resolve_exact "$1")" || exit 1
  clone_build "$slug" || exit 1
}

cmd_remove() {
  local query="" purge=0 slug data code label a
  for a in "$@"; do
    case "$a" in
      --purge) purge=1 ;;
      -*) die "unknown option: $a" ;;
      *) query="$a" ;;
    esac
  done
  [ -n "$query" ] || die "usage: cdt remove <account> [--purge]"
  slug="$(account_resolve_exact "$query")" || exit 1
  data="$(account_data_dir "$slug")"
  code="$(account_get "$slug" CodeConfigDir 2>/dev/null)"
  label="$(account_label "$slug")"
  # Any Claude on this data dir counts, also one started by another launcher.
  if clone_is_running "$slug" || [ -n "$(account_pid "$slug")" ]; then
    die "$label is running; quit it first."
  fi
  # Only data dirs this tool created are ever purged; imported ones belong to the user.
  case "$data" in
    "$CDT_PROFILES_DIR"/*) ;;
    *) [ "$purge" = 1 ] && info "imported data dir, never purged: $data"; purge=0 ;;
  esac
  if [ "$purge" = 1 ] && [ -e "$data" ]; then
    confirm "Move the data dir of $label to the Trash? $data" ||
      die "cancelled; nothing removed."
  fi
  clone_remove "$slug" || exit 1
  update_block_remove "$data"
  rm -f "$CDT_ICONS_DIR/$slug.icns"
  account_delete "$slug"
  info "unregistered: $label"
  if [ "$purge" = 1 ] && [ -e "$data" ]; then
    move_to_trash "$data" || exit 1
  elif [ -e "$data" ]; then
    info "kept data dir: $data"
  fi
  # The account's own Claude Code folder holds its sign-in and history: never removed here.
  if [ -n "$code" ] && [ -e "$code" ]; then info "kept Claude Code folder: $code"; fi
}