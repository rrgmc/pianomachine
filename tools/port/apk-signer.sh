#!/usr/bin/env bash
#
# Says which key signed an APK or an App Bundle.
#
#   bash tools/port/apk-signer.sh <apk|aab>        # prints one line naming the signer
#   bash tools/port/apk-signer.sh --cn <apk|aab>   # prints the certificate's CN alone, for a test to read
#
# Copied from KaraokeMachine's, with PianoMachine's variable named.
#
# **A report, not a gate.** apk.sh runs it after a release build so the answer is visible at the
# moment of building, beside Gradle's own line: absent means the lesser build, and every report says
# which one it just made. What refuses to *publish* a debug-signed APK is `tools/dist/release.sh`,
# because a release is the place the answer has to be acted on rather than read.
#
# **A missing apksigner is said rather than swallowed.** It lives in the Android SDK's build-tools
# and nothing else here needs it, so a machine that builds APKs perfectly well may not have one; a
# report that silently said nothing would read like a build that signed nothing.
#
# **An App Bundle (.aab) is signed as a JAR is**, which apksigner does not read, so the JDK's keytool
# does: the one in `JAVA_HOME`, else on PATH.

set -euo pipefail

CN_ONLY=0
APK=""
while [ $# -gt 0 ]; do
  case "$1" in
    --cn) CN_ONLY=1 ;;
    -h|--help) echo "usage: bash tools/port/apk-signer.sh [--cn] <apk|aab>"; exit 0 ;;
    *) APK="$1" ;;
  esac
  shift
done

[ -n "$APK" ] || { echo "apk-signer: name an APK" >&2; exit 2; }
[ -f "$APK" ] || { echo "apk-signer: no such APK -- $APK" >&2; exit 2; }

# The newest build-tools that has one. `sort -V` so 36.1.0 beats 9.0.0, which a lexical sort does not.
find_apksigner() {
  local sdk dir
  if command -v apksigner >/dev/null 2>&1; then command -v apksigner; return 0; fi
  sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-${LOCALAPPDATA:-$HOME}/Android/Sdk}}"
  [ -d "$sdk/build-tools" ] || return 1
  while read -r dir; do
    for name in apksigner.bat apksigner; do
      [ -f "$dir/$name" ] && { printf '%s' "$dir/$name"; return 0; }
    done
  done < <(find "$sdk/build-tools" -maxdepth 1 -mindepth 1 -type d | sort -Vr)
  return 1
}

# The JDK's keytool, for a bundle.
find_keytool() {
  local home="${JAVA_HOME:-}" name
  command -v cygpath >/dev/null 2>&1 && [ -n "$home" ] && home="$(cygpath -u "$home")"
  for name in keytool keytool.exe; do
    [ -n "$home" ] && [ -f "$home/bin/$name" ] && { printf '%s' "$home/bin/$name"; return 0; }
  done
  command -v keytool
}

case "$APK" in
  *.aab) TOOL="keytool in JAVA_HOME or on PATH" FIND=find_keytool ;;
  *) TOOL="apksigner in the Android SDK's build-tools" FIND=find_apksigner ;;
esac
if ! SIGNER="$("$FIND")"; then
  [ "$CN_ONLY" -eq 1 ] && exit 1
  echo "   signed  unknown -- no $TOOL"
  exit 0
fi

# apksigner prints one certificate line per signer, and there is one signer here. Build-tools 36
# and older label it `Signer #1 certificate DN:`; 37 labels it by scheme, `V3.0 Signer: certificate
# DN:`. Both forms are read, because the newest build-tools installed is the one used.
case "$APK" in
  # `Owner:` is in keytool's English, whatever the machine speaks.
  *.aab)
    CERT="$("$SIGNER" -J-Duser.language=en -printcert -jarfile "$APK" 2>/dev/null |
      sed -n 's/^Owner: //p' | head -1)"
    ;;
  *)
    CERT="$("$SIGNER" verify --print-certs "$APK" 2>/dev/null |
      sed -n -E 's/^(Signer #1|V[0-9.]+ Signer:) certificate DN: //p' | head -1)"
    ;;
esac

if [ -z "$CERT" ]; then
  [ "$CN_ONLY" -eq 1 ] && exit 1
  echo "   signed  nothing that names a certificate"
  exit 0
fi

CN="$(printf '%s' "$CERT" | sed -n 's/.*CN=\([^,]*\).*/\1/p')"

if [ "$CN_ONLY" -eq 1 ]; then
  printf '%s\n' "$CN"
  exit 0
fi

if [ "$CN" = "Android Debug" ]; then
  echo "   signed  the debug key -- PM_ANDROID_KEYSTORE is unset, so this file is for no release"
else
  echo "   signed  $CN"
fi
