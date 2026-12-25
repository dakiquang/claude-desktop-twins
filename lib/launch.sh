# shellcheck shell=bash
# Open, focus and list accounts. Opening never starts a second instance on a data dir
# that is in use: Claude does not always hand off to the running instance, and two
# writers on one profile corrupt IndexedDB.

CDT_OPEN="${CDT_OPEN:-open}"

# PIDs of Claude main processes running on a data dir, one per line. Only processes
# whose executable is a Claude binary count, so a shell whose command line mentions
# the path is never mistaken for a running account.
#
# The flag must be followed by the next flag or the end of the command line, so
# "/x/Claude" does not match a process on "/x/Claude Work". Plain Claude.app runs on
# the default data dir without the flag, so for that dir a flagless process counts.
data_dir_pids() { # data_dir
  local pid cmd is_default=0
  [ "$1" = "$CDT_DEFAULT_DATA_DIR" ] && is_default=1
  for pid in $(ps -axo pid=,comm= | awk '/\/Contents\/MacOS\/Claude$/ {print $1}'); do
    cmd="$(ps -o command= -p "$pid" 2>/dev/null) "
    case "$cmd" in
      *" --user-data-dir=$1 -"*|*" --user-data-dir=$1 ") echo "$pid" ;;
      *" --user-data-dir="*) ;;
      *) [ "$is_default" = 1 ] && echo "$pid" ;;
    esac
  done
  return 0
}

account_pid() { # slug -> first main PID, empty when not running
  data_dir_pids "$(account_data_dir "$1")" | head -n 1
}

account_focus() { # slug pid
  local h
  h="$(clone_path "$1")/Contents/MacOS/cdt-helper"
  if [ -x "$h" ] && "$h" --focus "$2" >/dev/null 2>&1; then
    return 0
  fi
  info "could not bring $(account_label "$1") forward; switch to it with Cmd-Tab."
  return 1
}

# End a launch of this account that is still waiting for its gate. macOS counts it as the
# running app, so `open` would only activate it and drop the flag that skips the gate.
gate_wait_end() { # slug
  local launcher pid kids _
  launcher="$(clone_path "$1")/Contents/MacOS/launcher"
  # LC_ALL as in clone_is_running: ps escapes accented letters without a UTF-8 locale.
  for pid in $(LC_ALL=en_US.UTF-8 ps -axo pid=,command= | CDT_LAUNCHER="/bin/bash $launcher" awk '
      { pid = $1; sub(/^ *[0-9]+ /, "") }
      $0 == ENVIRON["CDT_LAUNCHER"] || index($0, ENVIRON["CDT_LAUNCHER"] " ") == 1 { print pid }'); do
    kids="$(pgrep -P "$pid")"
    # shellcheck disable=SC2086 # one PID per word
    kill "$pid" $kids 2>/dev/null
    for _ in 1 2 3 4 5 6 7 8 9 10; do
      kill -0 "$pid" 2>/dev/null || break
      sleep 0.1
    done
  done
  return 0
}

account_open() { # slug
  local slug="$1" label pid app
  label="$(account_label "$slug")"
  pid="$(account_pid "$slug")"
  if [ -n "$pid" ]; then
    info "$label is running (pid $pid); bringing it forward."
    account_focus "$slug" "$pid"
    return 0
  fi
  app="$(clone_path "$slug")"
  [ -d "$app" ] || { err "no app for $label at $app. Run: cdt rebuild $label"; return 1; }
  clone_is_stale "$slug" && info "$(stale_message "$slug")"
  info "opening $label"
  # An open from the command line skips the account's launch gate, if it has one.
  if clone_is_gated "$slug"; then
    gate_wait_end "$slug"
    "$CDT_OPEN" "$app" --args "$CDT_SKIP_GATE_FLAG"
  else
    "$CDT_OPEN" "$app"
  fi
}

describe_account() { # slug -> one line for menus and list
  local s="$1" tags=""
  [ -n "$(account_pid "$s")" ] && tags="$tags [running]"
  account_is_empty "$s" && tags="$tags [empty, sign in needed]"
  clone_is_stale "$s" && tags="$tags [stale]"
  printf '%s (%s)%s' "$(account_label "$s")" "$s" "$tags"
}

cmd_open() {
  local slug
  if [ -z "${1:-}" ]; then
    cmd_menu
    return
  fi
  slug="$(account_resolve "$1")" || exit 1
  account_open "$slug" || exit 1
}

cmd_menu() {
  local slugs=() opts=() s
  for s in $(account_slugs); do
    slugs+=("$s")
    opts+=("$(describe_account "$s")")
  done
  if [ ${#slugs[@]} -eq 0 ]; then
    info "no accounts yet: run cdt add <account>"
    return 0
  fi
  PS3="Account number (Ctrl-C to quit): "
  select _ in "${opts[@]}"; do
    case "$REPLY" in
      ''|*[!0-9]*) info "not a number in the list"; continue ;;
    esac
    if [ "$REPLY" -lt 1 ] || [ "$REPLY" -gt ${#slugs[@]} ]; then
      info "not a number in the list"
      continue
    fi
    account_open "${slugs[$((REPLY - 1))]}" || exit 1
    return 0
  done
  return 1
}

_list_state() { # slug -> current|stale|missing
  if [ -z "$(clone_version "$1")" ]; then echo missing
  elif clone_is_stale "$1"; then echo stale
  else echo current
  fi
}

_list_json() {
  local s items="" item pid icon running
  for s in $(account_slugs); do
    pid="$(account_pid "$s" | head -n 1)"
    running=1; [ -n "$pid" ] && running=0
    icon="$(account_get "$s" IconFile 2>/dev/null)"
    item="{$(json_join \
      "\"label\":$(json_str "$(account_label "$s")")" \
      "\"slug\":$(json_str "$s")" \
      "\"bundle_id\":$(json_str "$(account_bundle_id "$s")")" \
      "\"data_dir\":$(json_str "$(account_data_dir "$s")")" \
      "\"app\":$(json_str "$(clone_path "$s")")" \
      "\"running\":$(json_bool "$running")" \
      "\"pid\":$(json_num_or_null "$pid")" \
      "\"clone_version\":$(json_str_or_null "$(clone_version "$s")")" \
      "\"state\":$(json_str "$(_list_state "$s")")" \
      "\"empty_data_dir\":$(account_is_empty "$s"; json_bool $?)" \
      "\"update_block\":$(json_str "$(update_block_state "$(account_data_dir "$s")")")" \
      "\"icon\":$(json_str_or_null "$icon")" \
      "\"code_config_dir\":$(json_str_or_null "$(account_get "$s" CodeConfigDir 2>/dev/null)")")}"
    items="${items:+$items,}$item"
  done
  printf '{"schema":%s,"version":%s,"claude_app":%s,"claude_version":%s,"accounts":[%s]}\n' \
    "$CDT_JSON_SCHEMA" "$(json_str "$CDT_VERSION")" "$(json_str "$CLAUDE_APP")" \
    "$(json_str_or_null "$(claude_version)")" "$items"
}

cmd_list() {
  local s current any=0 running version empty state
  case "${1:-}" in
    --json) _list_json; return 0 ;;
    "") ;;
    *) die "usage: cdt list [--json]" ;;
  esac
  current="$(claude_version)"
  printf '%-32s %-24s %-8s %-14s %s\n' LABEL SLUG RUNNING CLONE STATE
  for s in $(account_slugs); do
    any=1
    running=no; [ -n "$(account_pid "$s")" ] && running=yes
    version="$(clone_version "$s")"; [ -n "$version" ] || version="missing"
    empty=""; account_is_empty "$s" && empty="empty data dir"
    if [ "$version" = "missing" ]; then
      state="no app; run: cdt rebuild $(account_label "$s")"
    elif clone_is_stale "$s"; then
      state="stale"
    else
      state="current"
    fi
    [ -n "$empty" ] && state="$state, $empty"
    printf '%-32s %-24s %-8s %-14s %s\n' "$(account_label "$s")" "$s" "$running" "$version" "$state"
  done
  [ "$any" = 1 ] || info "no accounts yet: run cdt add <account>"
  info "Claude.app: ${current:-not found at $CLAUDE_APP}"
  for s in $(account_slugs); do
    if [ -n "$(clone_version "$s")" ] && clone_is_stale "$s"; then
      info "$(stale_message "$s")"
    fi
  done
}
