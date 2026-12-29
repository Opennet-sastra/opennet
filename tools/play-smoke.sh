#!/usr/bin/env bash
# Install the app on the connected emulator and check that it starts, shows
# its page clear of the system bars, and survives the demo and the back key.
#
#   tools/play-smoke.sh <apk> <folder for screenshots>
set -euo pipefail

apk=$1 screens=$2
package=io.github.opennet_sastra.opennet
die() { echo "::error::play-smoke: $*" >&2; adb logcat -d -t 400 '*:W' | tail -120 >&2; exit 1; }
alive() { adb shell pidof "$package" >/dev/null || die "the app is not running $1"; }
shot() { adb exec-out screencap -p > "$screens/$1.png"; }
# Text on the screen, WebView included, once it is there.
dump() { adb shell uiautomator dump /sdcard/ui.xml >/dev/null 2>&1 && adb shell cat /sdcard/ui.xml || true; }
wait_for() { # <exact text> → its tap position
    local at
    for _ in $(seq 30); do
        at=$(dump | tr '>' '\n' | grep -E "(text|content-desc)=\"$1\"" | tail -1 |
            sed -nE 's/.*bounds="\[([0-9]+),([0-9]+)\]\[([0-9]+),([0-9]+)\]".*/\1 \2 \3 \4/p') || true
        if [[ -n "$at" ]]; then
            read -r l t r b <<<"$at"
            echo "$(((l + r) / 2)) $(((t + b) / 2))"
            return
        fi
        sleep 3
    done
    return 1
}

mkdir -p "$screens"
adb shell getprop ro.product.cpu.abilist
# A slow emulator's "System UI isn't responding" would cover the page. Our own
# freezes still count: they are looked up in the log at the end.
adb shell settings put global hide_error_dialogs 1
adb shell am broadcast -a android.intent.action.CLOSE_SYSTEM_DIALOGS >/dev/null || true
adb install "$apk"
# Its prompt would cover the page.
adb shell pm grant "$package" android.permission.POST_NOTIFICATIONS
adb logcat -c
adb shell monkey -p "$package" -c android.intent.category.LAUNCHER 1 >/dev/null
sleep 10
alive "after its start"
shot 1-start
if at=$(wait_for "Continue"); then # the theme picker of a first start
    # shellcheck disable=SC2086
    adb shell input tap $at
    sleep 5
fi
at=$(wait_for "Try the demo") || { shot 2-no-demo; dump | head -c 6000; die "no \"Try the demo\" on the first screen"; }
shot 2-sign-in
# shellcheck disable=SC2086
adb shell input tap $at
wait_for "Exit demo" >/dev/null || { shot 3-no-home; die "the demo did not open"; }
shot 3-demo
alive "in the demo"
adb shell input keyevent KEYCODE_BACK
sleep 2
shot 4-back
if adb logcat -d | grep -E "Process: $package|Fatal signal .*opennet|ANR in $package" -B 2 -A 15; then
    die "the app crashed or froze"
fi
echo "play-smoke: starts, opens the demo, handles back"
