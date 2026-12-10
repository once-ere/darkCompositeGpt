#!/bin/bash
# Publish this project's dark-spinor work to once-ere/darkCompositeGpt main.
# By default, publish immediately and repeat every 60 seconds; stop with Ctrl-C.
# Run once only with: ./push_to_main.sh --once
set -euo pipefail

# Resolve this before entering the loop. Using "$0" later can fail when the
# script was started as `bash push_to_main.sh`, because $0 has no directory
# component and the current directory is not normally searched through PATH.
SCRIPT_PATH="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/$(basename "${BASH_SOURCE[0]}")"

case "${1:-}" in
  "")
    printf '%s\n' "Starting recurring main-branch publishing now."
    while true; do
      if "$SCRIPT_PATH" --once; then
        printf '%s\n' "Next main-branch publish in 60 seconds. Press Ctrl-C to stop."
      else
        printf '%s\n' "Publish failed; retrying in 60 seconds."
      fi
      sleep 60
    done
    ;;
  --once)
    shift
    if [ "$#" -ne 0 ]; then
      printf '%s\n' "Usage: ./push_to_main.sh [--once]" >&2
      exit 2
    fi
    ;;
  *)
    printf '%s\n' "Usage: ./push_to_main.sh [--once]" >&2
    exit 2
    ;;
esac

PROJECT_ROOT="$(cd "$(dirname "$0")" && pwd)"
REMOTE_URL="https://github.com/once-ere/darkCompositeGpt.git"
TEMP_ROOT="$(mktemp -d "${TMPDIR:-/tmp}/darkCompositeGpt-main.XXXXXX")"
CHECKOUT="$TEMP_ROOT/checkout"

cleanup() { rm -rf "$TEMP_ROOT"; }
trap cleanup EXIT

if ! command -v git >/dev/null 2>&1; then
  printf '%s\n' "Git is required. Install Git, then run this script again." >&2
  exit 1
fi
if ! git -C "$PROJECT_ROOT" rev-parse --show-toplevel >/dev/null 2>&1; then
  printf '%s\n' "Cannot find the local Git repository at: $PROJECT_ROOT" >&2
  exit 1
fi
GIT_NAME="$(git -C "$PROJECT_ROOT" config --get user.name || true)"
GIT_EMAIL="$(git -C "$PROJECT_ROOT" config --get user.email || true)"
if [ -z "$GIT_NAME" ] || [ -z "$GIT_EMAIL" ]; then
  printf '%s\n' "Set Git user.name and user.email in this repository before publishing." >&2
  exit 1
fi

printf '%s\n' "Getting the latest destination main branch..."
git clone --quiet --branch main --single-branch "$REMOTE_URL" "$CHECKOUT"
git -C "$CHECKOUT" config user.name "$GIT_NAME"
git -C "$CHECKOUT" config user.email "$GIT_EMAIL"

# Remove any Cargo build cache from an earlier publish. Cargo can recreate it,
# and committed build output is machine-specific rather than source.
if [ -d "$CHECKOUT/research/dark_spinor" ]; then
  find "$CHECKOUT/research/dark_spinor" -type d -name target -prune -exec rm -rf {} +
fi

# Copy only the dark-spinor research package. Ignore OS metadata and the
# unrelated project-wide ignore-file copy at the package root. Keep the Cargo
# package's own .gitignore so future builds stay out of version control.
while IFS= read -r -d '' file; do
  if [ "$file" = "$PROJECT_ROOT/research/dark_spinor/.gitignore" ] || [ "$(basename "$file")" = ".DS_Store" ]; then
    continue
  fi
  relative="${file#"$PROJECT_ROOT"/}"
  mkdir -p "$CHECKOUT/$(dirname "$relative")"
  cp -p "$file" "$CHECKOUT/$relative"
done < <(find "$PROJECT_ROOT/research/dark_spinor" -type d \( -name target -o -name .git \) -prune -o -type f \( -name '*.aux' -o -name '*.out' -o -name '*.fls' -o -name '*.fdb_latexmk' -o -name '*.log' \) -prune -o -type f -print0)

for file in "NEW HARD RULES.md" "NEW HARD RULES.tex" "NEW HARD RULES.pdf" auto_push_every_60s.sh push_to_main.sh; do
  if [ -f "$PROJECT_ROOT/$file" ]; then
    cp -p "$PROJECT_ROOT/$file" "$CHECKOUT/$file"
  fi
done

git -C "$CHECKOUT" add -A -- research/dark_spinor "NEW HARD RULES.md" "NEW HARD RULES.tex" "NEW HARD RULES.pdf" auto_push_every_60s.sh push_to_main.sh
if git -C "$CHECKOUT" diff --cached --quiet; then
  printf '%s\n' "The project files already match main; there is nothing new to push."
  exit 0
fi

git -C "$CHECKOUT" commit -m "Publish dark-spinor research package"
for attempt in 1 2 3; do
  if git -C "$CHECKOUT" push origin HEAD:refs/heads/main; then
    commit="$(git -C "$CHECKOUT" rev-parse --short HEAD)"
    printf '\nPublished commit %s to main.\n' "$commit"
    printf '%s\n' "https://github.com/once-ere/darkCompositeGpt/tree/main"
    exit 0
  fi
  if [ "$attempt" -lt 3 ]; then
    printf '%s\n' "main changed during the push; syncing the latest main and retrying..."
    git -C "$CHECKOUT" fetch origin main
    if ! git -C "$CHECKOUT" rebase origin/main; then
      git -C "$CHECKOUT" rebase --abort || true
      printf '%s\n' "A main-branch conflict needs review. No force-push was attempted." >&2
      exit 1
    fi
  fi
done
printf '%s\n' "Could not push after three attempts. Check GitHub access and try again." >&2
exit 1
