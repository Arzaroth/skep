#!/usr/bin/env bash
set -euo pipefail
umask 077

stop() { printf 'skep: %s\n' "$*" >&2; exit 1; }

consent() {
  local answer
  printf '%s [y/N] ' "$1" >/dev/tty
  read -r answer </dev/tty
  [[ $answer == y || $answer == Y ]] || stop "Cancelled. No changes made."
}

install_skep() {
  local release=https://github.com/Arzaroth/skep/releases/latest/download
  local expected actual
  curl -qfsSL --proto '=https' "$release/$asset" -o "$work/skep"
  curl -qfsSL --proto '=https' "$release/SHA256SUMS" -o "$work/checksums"
  expected=$(awk -v asset="$asset" '$2 == asset {print $1}' "$work/checksums")
  if command -v sha256sum >/dev/null; then
    actual=$(sha256sum < "$work/skep")
  else
    actual=$(shasum -a 256 < "$work/skep")
  fi
  [[ $expected =~ ^[0-9a-f]{64}$ && $actual == "$expected "* ]] || stop "Release checksum mismatch."
  chmod 755 "$work/skep"
  ln "$work/skep" "$bin"
}

start_linux() {
  cat > "$work/service" <<'UNIT'
[Unit]
Description=skep agent

[Service]
Environment=PATH=%h/.local/bin:/usr/local/bin:/usr/bin:/bin
ExecStart=%h/.local/bin/skep agent
Restart=on-failure
RestartSec=10

[Install]
WantedBy=default.target
UNIT
  (set -C; cat < "$work/service" > "$unit")
  systemctl --user daemon-reload
  systemctl --user enable --now skep-agent.service
}

start_mac() {
  local plist="$work/service.plist"
  plutil -create xml1 "$plist"
  plutil -insert Label -string net.arzaroth.skep.agent "$plist"
  plutil -insert ProgramArguments -array "$plist"
  plutil -insert ProgramArguments.0 -string "$bin" "$plist"
  plutil -insert ProgramArguments.1 -string agent "$plist"
  plutil -insert EnvironmentVariables -dictionary "$plist"
  plutil -insert EnvironmentVariables.PATH -string "$HOME/.local/bin:/opt/homebrew/bin:/usr/local/bin:/usr/bin:/bin" "$plist"
  plutil -insert KeepAlive -bool YES "$plist"
  (set -C; cat < "$plist" > "$unit")
  launchctl bootstrap "gui/$(id -u)" "$unit"
}

setup_agent() {
  local hub=$1 platform=$2 access=$3 options=$4 asset unit code
  read -r code
  [[ $code =~ ^[0-9a-f]{64}$ ]] || stop "Invalid setup code."
  local bin="$HOME/.local/bin/skep" state="$HOME/.local/state/skep" config="$HOME/.config/skep/config.toml"
  case "$hub" in https://*) ;; *) stop "Invalid hub address." ;; esac
  case "$platform/$(uname -s)/$(uname -m)" in
    linux/Linux/x86_64|linux/Linux/aarch64)
      asset=skep-linux-$(uname -m)
      unit="$HOME/.config/systemd/user/skep-agent.service"
      systemctl --user show-environment >/dev/null || stop "Sign in to a systemd user session first."
      ;;
    mac/Darwin/arm64)
      asset=skep-macos-aarch64
      unit="$HOME/Library/LaunchAgents/net.arzaroth.skep.agent.plist"
      launchctl print "gui/$(id -u)" >/dev/null || stop "Sign in to the Mac desktop first."
      ;;
    *) stop "Choose Linux (x86_64 or aarch64) or macOS (Apple silicon) on the hub." ;;
  esac
  [[ ${XDG_STATE_HOME:-$HOME/.local/state} == "$HOME/.local/state" && ${XDG_CONFIG_HOME:-$HOME/.config} == "$HOME/.config" ]] ||
    stop "Custom XDG directories detected. Use skep join and configure the service manually."
  for path in "$unit" "$state/link.json" "$state/pending-token"; do
    [[ ! -e $path && ! -L $path ]] || stop "$path already exists. Keeping your setup."
  done
  case "$access/$options" in
    trusted/none|report/none) ;;
    trusted/actions|trusted/cleanup|report/packages)
      [[ ! -e $config && ! -L $config ]] || stop "Keeping $config. Set permissions there and create a command without extra options."
      ;;
    *) stop "Invalid permissions." ;;
  esac
  printf 'Install the skep user service for %s (%s). This shares machine reports and agent setup.\n' "$hub" "$access"
  if [[ $access == trusted ]]; then
    printf 'Trusted access allows fleet reads and jobs subject to local settings.\n'
  fi
  consent "Connect this machine?"
  if [[ $options == actions || $options == cleanup ]]; then
    consent "Allow the hub to run actions, including tool updates and stopping jobs?"
  fi
  if [[ $options == cleanup ]]; then consent "Allow permanent deletion of eligible outputs and merged worktrees?"; fi
  if [[ $options == packages ]]; then consent "Share installed package names and versions?"; fi

  mkdir -p "$HOME/.local/bin" "$state" "$(dirname "$unit")"
  work=$(mktemp -d "$HOME/.local/bin/.skep-setup.XXXXXXXX")
  trap 'rm -rf "$work"' EXIT
  if [[ ! -e $bin ]]; then install_skep; fi
  [[ -x $bin ]] || stop "$bin is not executable."
  if [[ $options != none ]]; then
    case "$("$bin" --version)" in
      "skep 0."[0-6].*) stop "Update skep to a release with these permissions or create a command without extra options." ;;
    esac
    mkdir -p "$(dirname "$config")"
    (
      set -C
      case "$options" in
        packages) printf '[hub]\nshare_packages = true\n' ;;
        actions) printf '[hub]\nallow_actions = true\n' ;;
        cleanup) printf '[hub]\nallow_actions = true\n\n[storage]\nallow_cleanup = true\n' ;;
      esac > "$work/config"
    )
  fi
  local token
  token=$(printf '%s' "$code" | curl -qfsS --data-binary @- "$hub/api/enroll") || stop "Could not pair. Check the hub and request a new command."
  [[ $token =~ ^[0-9a-f]{64}$ ]] || stop "Unexpected reply from the hub."
  if ! printf '%s\n' "$token" | "$bin" join "$hub"; then
    (set -C; printf '%s\n' "$token" > "$state/pending-token")
    stop "Retry with $bin join $hub < $state/pending-token and remove the private token file afterwards."
  fi
  unset token
  if [[ $options != none ]]; then (set -C; cat < "$work/config" > "$config"); fi
  if [[ $platform == linux ]]; then start_linux; else start_mac; fi
  printf 'skep agent started. Check Machines on the hub.\n'
}

setup_agent "$@"
