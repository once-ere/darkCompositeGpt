#!/bin/bash
# Re-publish the dark-spinor package to the requested repository's main branch
# immediately, then repeat once every 60 seconds. Stop with Ctrl-C.
set -u

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
PROJECT_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"
PUBLISHER="$PROJECT_ROOT/push_to_main.sh"

if [ ! -x "$PUBLISHER" ]; then
  printf 'Cannot find the main-branch publisher: %s\n' "$PUBLISHER" >&2
  exit 1
fi

while true; do
  "$PUBLISHER"
  result=$?
  if [ "$result" -eq 0 ]; then
    printf '%s\n' "Next automatic check in 60 seconds. Press Ctrl-C to stop."
  else
    printf '%s\n' "Publish did not finish successfully; it will retry in 60 seconds."
  fi
  sleep 60
done
