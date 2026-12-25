#!/usr/bin/env bats
# The launch gate: a program named by CDT_LAUNCH_GATE that may keep an account closed.

load test_helper

setup_file() { build_fixtures; }
setup() {
  common_setup
  GATE="$BATS_TEST_TMPDIR/gate"
  GATE_LOG="$BATS_TEST_TMPDIR/gate.log"
  CLAUDE_LOG="$BATS_TEST_TMPDIR/claude.log"
  gate_exits 0
}
teardown() { common_teardown; }

gate_exits() { # code
  mkdir -p "$(dirname "$GATE")"
  printf '#!/bin/bash\nprintf "%%s\\n" "$*" >> %q\nexit %s\n' "$GATE_LOG" "$1" > "$GATE"
  chmod +x "$GATE"
}

launcher() { echo "$APPS/work@example.com.app/Contents/MacOS/launcher"; }
registry() { echo "$DATA_ROOT/accounts/workexamplecom.plist"; }

# Swap the account's Claude for a script that records its arguments, one per line.
record_claude() {
  printf '#!/bin/bash\nprintf "%%s\\n" "$@" >> %q\n' "$CLAUDE_LOG" > "$(dirname "$(launcher)")/Claude"
}

add_gated() {
  CDT_LAUNCH_GATE="$GATE" "$CDT" add work@example.com >/dev/null
  record_claude
}

@test "without CDT_LAUNCH_GATE the launcher is unchanged and nothing is recorded" {
  "$CDT" add work@example.com
  run plutil -extract LaunchGate raw "$(registry)"
  [ "$status" -ne 0 ]
  {
    printf '#!/bin/bash\n'
    printf '# Starts this account on its own data dir. exec keeps the PID, so LaunchServices\n'
    printf '# sees the bundle.\n'
    printf 'exec "$(dirname "$0")/Claude" --user-data-dir=%q "$@"\n' "$DATA_ROOT/profiles/workexamplecom"
  } > "$BATS_TEST_TMPDIR/expected"
  cmp "$BATS_TEST_TMPDIR/expected" "$(launcher)"
}

@test "add and import with CDT_LAUNCH_GATE record the gate and build a signed gated clone" {
  mkdir -p "$BATS_TEST_TMPDIR/old"
  export CDT_LAUNCH_GATE="$GATE"
  "$CDT" add work@example.com
  "$CDT" import "$BATS_TEST_TMPDIR/old" --as old@example.com
  [ "$(plutil -extract LaunchGate raw "$(registry)")" = 1 ]
  [ "$(plutil -extract LaunchGate raw "$DATA_ROOT/accounts/oldexamplecom.plist")" = 1 ]
  grep -qF "$GATE" "$(launcher)"
  grep -qF "$GATE" "$APPS/old@example.com.app/Contents/MacOS/launcher"
  codesign --verify --strict "$APPS/work@example.com.app"
}

@test "rebuild gates only an account added with a gate, and only while the variable is set" {
  "$CDT" add personal@example.com
  add_gated
  CDT_LAUNCH_GATE="$GATE" "$CDT" rebuild personal@example.com
  ! grep -qF "$GATE" "$APPS/personal@example.com.app/Contents/MacOS/launcher" || false
  "$CDT" rebuild work@example.com
  ! grep -qF "$GATE" "$(launcher)" || false
  CDT_LAUNCH_GATE="$GATE" "$CDT" rebuild work@example.com
  grep -qF "$GATE" "$(launcher)"
}

@test "changing the icon keeps the gate only while the variable is set" {
  printf 'icnsfake' > "$BATS_TEST_TMPDIR/a.icns"
  add_gated
  CDT_LAUNCH_GATE="$GATE" "$CDT" icon set work@example.com "$BATS_TEST_TMPDIR/a.icns"
  grep -qF "$GATE" "$(launcher)"
  CDT_LAUNCH_GATE="$GATE" "$CDT" icon reset work@example.com
  grep -qF "$GATE" "$(launcher)"
  "$CDT" icon set work@example.com "$BATS_TEST_TMPDIR/a.icns"
  ! grep -qF "$GATE" "$(launcher)" || false
}

@test "add and import stop when the gate cannot be recorded" {
  REAL_PLUTIL="$(command -v plutil)"
  mkdir -p "$BATS_TEST_TMPDIR/bin" "$BATS_TEST_TMPDIR/old"
  printf '#!/bin/bash\n[ "$1" != -extract ] && [ "$2" = LaunchGate ] && exit 1\nexec %q "$@"\n' "$REAL_PLUTIL" > "$BATS_TEST_TMPDIR/bin/plutil"
  chmod +x "$BATS_TEST_TMPDIR/bin/plutil"
  export PATH="$BATS_TEST_TMPDIR/bin:$PATH" CDT_LAUNCH_GATE="$GATE"
  run "$CDT" add work@example.com
  [ "$status" -eq 1 ]
  [[ "$output" == *"cannot record the launch gate"* ]] || false
  [ ! -e "$(registry)" ]
  [ ! -e "$DATA_ROOT/profiles/workexamplecom" ]
  [ ! -e "$APPS/work@example.com.app" ]
  run "$CDT" import "$BATS_TEST_TMPDIR/old" --as old@example.com
  [ "$status" -eq 1 ]
  [ ! -e "$DATA_ROOT/accounts/oldexamplecom.plist" ]
  [ -d "$BATS_TEST_TMPDIR/old" ]
}

@test "a gate path that is not absolute is ignored with a warning" {
  CDT_LAUNCH_GATE="gate" run "$CDT" add work@example.com
  [ "$status" -eq 0 ]
  [[ "$output" == *"CDT_LAUNCH_GATE is not an absolute path"* ]] || false
  run plutil -extract LaunchGate raw "$(registry)"
  [ "$status" -ne 0 ]
  ! grep -q cdt-skip-gate "$(launcher)" || false
}

@test "exit code 10 keeps the account closed, and the gate gets the account's slug" {
  add_gated
  gate_exits 10
  run "$(launcher)"
  [ "$status" -eq 0 ]
  [ "$(cat "$GATE_LOG")" = workexamplecom ]
  [ ! -e "$CLAUDE_LOG" ]
}

@test "any other exit code opens the account with its arguments" {
  add_gated
  for code in 0 1 9 11 126 127; do
    rm -f "$CLAUDE_LOG"
    gate_exits "$code"
    "$(launcher)" --one "two words"
    [ "$(cat "$CLAUDE_LOG")" = "--user-data-dir=$DATA_ROOT/profiles/workexamplecom"$'\n--one\ntwo words' ]
  done
}

@test "a gate that is missing, not executable, a folder or killed opens the account" {
  add_gated
  for state in missing plain folder killed; do
    rm -rf "$GATE" "$CLAUDE_LOG"
    case $state in
      plain) gate_exits 10; chmod -x "$GATE" ;;
      folder) mkdir "$GATE" ;;
      killed) printf '#!/bin/bash\nkill -9 $$\n' > "$GATE"; chmod +x "$GATE" ;;
    esac
    run "$(launcher)"
    [ "$status" -eq 0 ]
    [ -s "$CLAUDE_LOG" ]
  done
}

@test "a gate path with spaces, quotes and a dollar sign works" {
  GATE="$BATS_TEST_TMPDIR/a b/it's \"\$HOME\"/gate"
  gate_exits 10
  add_gated
  run "$(launcher)"
  [ "$status" -eq 0 ]
  [ "$(cat "$GATE_LOG")" = workexamplecom ]
  [ ! -e "$CLAUDE_LOG" ]
}

@test "cdt open skips the gate and Claude never sees the flag" {
  add_gated
  gate_exits 10
  # Like the real open: run the app's launcher with what follows --args.
  cat > "$CDT_OPEN" <<'STUB'
#!/bin/bash
app="$1"; shift
[ "${1:-}" = --args ] && shift
exec "$app/Contents/MacOS/launcher" "$@"
STUB
  run "$CDT" open work
  [ "$status" -eq 0 ]
  [ ! -e "$GATE_LOG" ]
  [ "$(cat "$CLAUDE_LOG")" = "--user-data-dir=$DATA_ROOT/profiles/workexamplecom" ]
}

@test "cdt open ends a launch still waiting for its gate, and no other account's" {
  add_gated
  CDT_LAUNCH_GATE="$GATE" "$CDT" add personal@example.com
  printf '#!/bin/bash\nexec sleep 30\n' > "$GATE"
  "$(launcher)" >/dev/null 2>&1 & waiting=$!
  "$APPS/personal@example.com.app/Contents/MacOS/launcher" >/dev/null 2>&1 & other=$!
  BG_PIDS="$BG_PIDS $waiting $other $(sleep 0.5; pgrep -P $waiting; pgrep -P $other)"
  disown -a
  run "$CDT" open work
  [ "$status" -eq 0 ]
  ! kill -0 "$waiting" 2>/dev/null || false
  kill -0 "$other"
  [ "$(cat "$OPEN_LOG")" = "$APPS/work@example.com.app --args --cdt-skip-gate" ]
}

@test "cdt open ends a waiting launch of an account with an accented name when no locale is set" {
  CDT_LAUNCH_GATE="$GATE" "$CDT" add "Công ty" >/dev/null
  printf '#!/bin/bash\nexec sleep 30\n' > "$GATE"
  "$APPS/Công ty.app/Contents/MacOS/launcher" >/dev/null 2>&1 & waiting=$!
  BG_PIDS="$BG_PIDS $waiting $(sleep 0.5; pgrep -P $waiting)"
  disown -a
  LC_ALL=C run "$CDT" open "Công ty"
  [ "$status" -eq 0 ]
  ! kill -0 "$waiting" 2>/dev/null || false
}

@test "cdt open passes no extra argument to an account without a gate" {
  "$CDT" add work@example.com
  "$CDT" open work
  [ "$(cat "$OPEN_LOG")" = "$APPS/work@example.com.app" ]
}

@test "the gate runs without the account's Claude Code folder in its environment" {
  add_gated
  plutil -replace CodeConfigDir -string "$BATS_TEST_TMPDIR/own-code" "$(registry)"
  CDT_LAUNCH_GATE="$GATE" "$CDT" rebuild work@example.com
  printf '#!/bin/bash\necho "[${CLAUDE_CONFIG_DIR:-}]" > %q\n' "$GATE_LOG" > "$GATE"
  record_claude
  env -u CLAUDE_CONFIG_DIR "$(launcher)"
  [ "$(cat "$GATE_LOG")" = "[]" ]
  [ -s "$CLAUDE_LOG" ]
}
