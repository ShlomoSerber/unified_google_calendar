#!/usr/bin/env bash
# Privacy gate (CLAUDE.md, "No real people, accounts or clients"). This repository is public: no real account,
# client, meeting or person may be committed. Fails when the index (tracked and staged content)
# holds an e-mail outside the placeholder list, a Meet code that is not a placeholder, a secret
# iCal address, or any term of the local, untracked `.private-denylist` (one term per line).
# Usage: bash scripts/check-private.sh      (also runs from .githooks/pre-commit and CI)
set -uo pipefail
cd "$(dirname "$0")/.."
fail=0
skip=(':!package-lock.json' ':!src-tauri/Cargo.lock' ':!THIRD-PARTY*' ':!*.woff2' ':!scripts/check-private.sh')

# Placeholder e-mails: reserved domains (RFC 2606), synthetic Google ids used by the fixtures,
# and the generic samples the docs already use.
ok_mail='@([a-z0-9.-]+\.)?example(\.com|\.org|\.net)?$|\.example$|@(group\.(v\.)?calendar\.)?google\.com$|^(me|cuenta|someone|my_calendar)@gmail\.com$|^(boss@x\.com|x@y\.com|x@googlemail\.com|webkit-changes@lists\.webkit\.org)$|@users\.noreply\.github\.com$|^git@github\.com$|^ubuntu-appindicators@ubuntu\.com$'
ok_meet='^(abc-defg-hij|new-meet-xyz|xxx-xxxx-xxx)$'

report() { echo "FAIL: $1"; fail=1; }

mails="$(git grep --cached -I -h -o -i -E '[a-z0-9._%+-]+@[a-z0-9-]+(\.[a-z0-9-]+)*\.[a-z]{2,}' -- . "${skip[@]}" \
  | tr '[:upper:]' '[:lower:]' | sort -u | grep -v -E '\.(png|svg|css|js|ts|json)$' | grep -v -E "$ok_mail" || true)"
if [ -n "$mails" ]; then
  report "e-mail addresses that are not placeholders (use someone@example.com):"
  while read -r m; do git grep --cached -I -n -i -F "$m" -- . "${skip[@]}" | head -3; done <<<"$mails"
else echo "ok: only placeholder e-mail addresses"; fi

meets="$(git grep --cached -I -h -o -E '(meet\.google\.com|tel\.meet)/[a-z]{3}-[a-z]{4}-[a-z]{3}' -- . "${skip[@]}" \
  | sed -E 's#.*/##' | sort -u | grep -v -E "$ok_meet" || true)"
if [ -n "$meets" ]; then
  report "Meet codes that are not placeholders (use abc-defg-hij):"
  while read -r m; do git grep --cached -I -n -F "$m" -- . "${skip[@]}" | head -3; done <<<"$meets"
else echo "ok: only placeholder Meet codes"; fi

if git grep --cached -I -n -E 'calendar/ical/[^/ ]+/private-[0-9a-f]{16,}' -- . "${skip[@]}"; then
  report "secret iCal address"
else echo "ok: no secret iCal address"; fi

if [ -f .private-denylist ]; then
  terms="$(grep -v -E '^\s*(#|$)' .private-denylist || true)"
  if [ -n "$terms" ] && git grep --cached -I -n -i -F -f <(printf '%s\n' "$terms") -- . "${skip[@]}" | head -20 | grep .; then
    report "term of .private-denylist found (use Acme, Globex, Initech)"
  else echo "ok: no term of .private-denylist"; fi
else
  echo "note: no .private-denylist here; only the generic checks ran"
fi

exit "$fail"
